// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-interface.cc, src/debug/debug-interface.h

use crate::builtin_definitions::builtin;
use crate::include::{v8_isolate, v8_primitive};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_date::Date;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_inspector::V8Inspector;
use crate::include::v8_internal::Internals;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::{Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::{Destroy, Maybe, New, just, just_5, just_copy};
use crate::include::v8_message::{Message, ScriptOrigin, ScriptOriginOptions};
use crate::include::v8_object::Object;
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{Name, String};
use crate::include::v8_promise::Promise;
use crate::include::v8_script::{CompilationDetails, NoCacheReason, ScriptCompiler, UnboundScript};
use crate::include::v8_value::Value;
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp};
use crate::lib::array::array;
use crate::lib::functional::{function_3, function_41};
use crate::lib::iterator::__wrap_iter;
use crate::lib::map::MapI32UnorderedSet;
use crate::lib::memory::{ConstructWithIsolate_2, Delete, allocator, default_delete, make_unique, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalScriptOrigin, optional};
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::{CallWithMode, CallWithSeed};
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{VectorScriptGlobal, VectorStringGlobal, vector};
use crate::src::api::api::{
    CallDepthScope, EnterV8BasicScope, EnterV8NoScriptNoExceptionScope, PrepareForDebugInterfaceExecutionScope, Utils,
    to_api_handle,
};
use crate::src::base::enum_set::BreakReasons;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::DisallowGarbageCollectionInRelease;
use crate::src::common::globals::{
    ACQUIRE_LOAD, ADAPT, AllocationType, IsStaticFlag, LanguageMode, MinimumCapacity, NativesFlag, REPLMode,
    ShouldThrow, TAGGED_SIZE, VariableMode, is_private_accessor_variable_mode_plain,
    is_private_method_or_accessor_variable_mode_plain, is_private_method_variable_mode_plain,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::logging::cmp_eq_impl_builtin;
use crate::src::copies::include::v8_maybe::nothing_i32;
use crate::src::copies::lib::functional::function;
use crate::src::date::date::{ToDateStringMode, to_date_string};
use crate::src::debug::{debug, debug_coverage, debug_wasm_objects, interface_types};
use crate::src::debug::debug::{BreakLocation, BreakPointKind, Debug, DisableBreak, ExceptionBreakType, IgnoreBreakMode};
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript};
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_property_iterator::DebugPropertyIterator;
use crate::src::debug::debug_stack_trace_iterator::DebugStackTraceIterator;
use crate::src::debug::debug_wasm_objects::get_wasm_function_debug_name;
use crate::src::debug::interface_types::{
    BreakLocationType, ConsoleCallArguments, ConsoleDelegate, CoverageMode, DebugAsyncActionType, Location,
};
use crate::src::execution::interrupts_scope;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope};
use crate::src::init::v8::V8;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::{contexts, name, objects, script, string, struct_};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{CastTraitsImpl, cast, is};
use crate::src::objects::contexts::{NativeContext, ScriptContextTable};
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::hash_table::{EphemeronHashTable, EphemeronHashTableShape, HashTable, ObjectHashTableBase};
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_pair, is_js_bound_function_heap_object, is_js_function_heap_object,
    is_js_global_proxy_heap_object, is_js_message_object, is_script, is_string, is_string_heap_object,
    is_wasm_value_object,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSDate, JSMessageObject, JSReceiver};
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::CastTraitsCppGCManagedBase;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_the_hole_object;
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::property_details::PRIVATE_NAMES_ONLY;
use crate::src::objects::scope_info::{LocalNamesRange, LocalNamesRangeIterator, ScopeInfo, ne};
use crate::src::objects::script::{OffsetFlag, ScriptCompilationState, ScriptIterator, ScriptPositionInfo, ScriptType};
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoScriptIterator};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{JSAny, Union};
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::code_serializer::AlignedCachedData;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::wasm::{wasm_disassembler, wasm_objects};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_disassembler::disassemble_wasm_module;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_module::{
    ModuleWireBytes, WasmDebugSymbols, WasmDebugSymbolsType, WasmFunction, get_containing_wasm_function,
};
use crate::src::wasm::wasm_objects::{WasmExportedFunctionData, WasmTrustedInstanceData};
#[cfg(not(feature = "libv8.so"))]
use crate::src::api::api::LINE_OFFSET_NOT_FOUND;
#[cfg(feature = "libv8.so")]
use crate::imports::LINE_OFFSET_NOT_FOUND;

pub type PrivateMemberFilter = i32;
pub mod private_member_filter {
    pub const PRIVATE_METHODS: i32 = 1;
    pub const PRIVATE_FIELDS: i32 = 1 << 1;
    pub const PRIVATE_ACCESSORS: i32 = 1 << 2;
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExceptionBreakState {
    NoBreakOnException = 0,
    BreakOnCaughtException = 1,
    BreakOnUncaughtException = 2,
    BreakOnAnyException = 3,
}

impl ExceptionBreakState {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::BreakOnAnyException as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StepAction {
    /// Step out of the current function.
    StepOut = 0,
    /// Step to the next statement in the current function.
    StepOver = 1,
    /// Step into new functions invoked or the next statement
    /// in the current function.
    StepInto = 2,
}

/// Record the reason for why the debugger breaks.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BreakReason {
    AlreadyPaused,
    Step,
    AsyncStep,
    Exception,
    Assert,
    DebuggerStatement,
    OOM,
    Scheduled,
    Agent,
}

/// An internal representation of the source for a given
/// `v8::debug::Script`, which can be a `v8::String`, in
/// which case it represents JavaScript source, or it can
/// be a managed pointer to a native Wasm module, or it
/// can be undefined to indicate that source is unavailable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptSource {
    pub _empty: u8,
}

/// Native wrapper around v8::internal::Script object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Script {
    pub _empty: u8,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GetSourceOffsetMode {
    Strict,
    Clamp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblyCollector {
    pub vptr: *const rt::Table,
}

impl DisassemblyCollector {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(DISASSEMBLY_COLLECTOR_VTABLE) } }

    #[inline(always)]
    pub unsafe fn reserve_line_count(this: *mut Self, count: usize) {
        ((**(this as *const *const DisassemblyCollectorVtable)).reserve_line_count)(this, count)
    }

    #[inline(always)]
    pub unsafe fn add_line(this: *mut Self, src: *const i8, length: usize, bytecode_offset: u32) {
        ((**(this as *const *const DisassemblyCollectorVtable)).add_line)(this, src, length, bytecode_offset)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblyCollectorVtable {
    pub reserve_line_count: unsafe fn(*mut DisassemblyCollector, usize),
    pub add_line: unsafe fn(*mut DisassemblyCollector, *const i8, usize, u32),
}

pub static DISASSEMBLY_COLLECTOR_VTABLE: rt::Const<(rt::VTable<DisassemblyCollectorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DisassemblyCollectorVtable {
            reserve_line_count: |p0, p1| rt::pure_virtual(),
            add_line: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

/// Specialization for wasm Scripts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmScript {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmScriptDebugSymbols {
    pub type_: DebugSymbolsType,
    pub external_url: span<i8, *const i8>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DebugSymbolsType {
    SourceMap,
    EmbeddedDWARF,
    ExternalDWARF,
}

impl ExceptionType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::PromiseRejection as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExceptionType {
    Exception,
    PromiseRejection,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugDelegate {
    pub vptr: *const rt::Table,
}

impl DebugDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(DEBUG_DELEGATE_VTABLE) } }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActionAfterInstrumentation {
    Pause,
    PauseIfBreakpointsHit,
    Continue,
}

impl DebugDelegate {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn dyn_script_compiled(this: *mut Self, script: Local<Script>, has_compile_error: bool) {
        ((**(this as *const *const DebugDelegateVtable)).script_compiled)(
            this,
            rt::same_bytes(script),
            has_compile_error,
        )
    }

    #[inline]
    pub unsafe fn script_compiled(this: *mut Self, script: Local<Script>, has_compile_error: bool) {}

    #[inline(always)]
    pub unsafe fn dyn_break_program_requested(
        this: *mut Self,
        paused_context: Local<Context>,
        inspector_break_points_hit: *const vector<i32, allocator<i32>>,
        break_reasons: BreakReasons,
    ) {
        ((**(this as *const *const DebugDelegateVtable)).break_program_requested)(
            this,
            rt::same_bytes(paused_context),
            inspector_break_points_hit,
            rt::same_bytes(break_reasons),
        )
    }

    /// |inspector_break_points_hit| contains id of breakpoints installed with
    /// debug::Script::set_breakpoint API.
    #[inline]
    pub unsafe fn break_program_requested(
        this: *mut Self,
        paused_context: Local<Context>,
        inspector_break_points_hit: *const vector<i32, allocator<i32>>,
        break_reasons: BreakReasons,
    ) {
    }
}

impl ActionAfterInstrumentation {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Pause as i32 || number > Self::Continue as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl DebugDelegate {
    #[inline(always)]
    pub unsafe fn dyn_break_on_instrumentation(
        this: *mut Self,
        paused_context: Local<Context>,
        instrumentation_id: i32,
    ) -> ActionAfterInstrumentation {
        ActionAfterInstrumentation::from_raw(
            ((**(this as *const *const DebugDelegateVtable)).break_on_instrumentation)(
                this,
                rt::same_bytes(paused_context),
                instrumentation_id,
            ),
        )
    }

    #[inline]
    pub unsafe fn break_on_instrumentation(
        this: *mut Self,
        paused_context: Local<Context>,
        instrumentation_id: i32,
    ) -> ActionAfterInstrumentation {
        ActionAfterInstrumentation::PauseIfBreakpointsHit
    }

    #[inline(always)]
    pub unsafe fn dyn_exception_thrown(
        this: *mut Self,
        paused_context: Local<Context>,
        exception: Local<Value>,
        promise: Local<Value>,
        is_uncaught: bool,
        exception_type: ExceptionType,
    ) {
        ((**(this as *const *const DebugDelegateVtable)).exception_thrown)(
            this,
            rt::same_bytes(paused_context),
            rt::same_bytes(exception),
            rt::same_bytes(promise),
            is_uncaught,
            exception_type as u32,
        )
    }

    #[inline]
    pub unsafe fn exception_thrown(
        this: *mut Self,
        paused_context: Local<Context>,
        exception: Local<Value>,
        promise: Local<Value>,
        is_uncaught: bool,
        exception_type: ExceptionType,
    ) {
    }

    #[inline(always)]
    pub unsafe fn dyn_is_function_blackboxed(
        this: *mut Self,
        script: Local<Script>,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        ((**(this as *const *const DebugDelegateVtable)).is_function_blackboxed)(
            this,
            rt::same_bytes(script),
            start,
            end,
        )
    }

    #[inline]
    pub unsafe fn is_function_blackboxed(
        this: *mut Self,
        script: Local<Script>,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        false
    }

    #[inline(always)]
    pub unsafe fn dyn_should_be_skipped(this: *mut Self, script: Local<Script>, line: i32, column: i32) -> bool {
        ((**(this as *const *const DebugDelegateVtable)).should_be_skipped)(this, rt::same_bytes(script), line, column)
    }

    #[inline]
    pub unsafe fn should_be_skipped(this: *mut Self, script: Local<Script>, line: i32, column: i32) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_should_enter_function(
        this: *mut Self,
        script: Local<Script>,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        ((**(this as *const *const DebugDelegateVtable)).should_enter_function)(
            this,
            rt::same_bytes(script),
            start,
            end,
        )
    }

    /// Only called during a StepOver prepared with {enter_functions}. Returns
    /// whether the step should enter the function spanning [start, end).
    #[inline]
    pub unsafe fn should_enter_function(
        this: *mut Self,
        script: Local<Script>,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        false
    }

    #[inline(always)]
    pub unsafe fn dyn_breakpoint_condition_evaluated(
        this: *mut Self,
        context: Local<Context>,
        breakpoint_id: i32,
        exception_thrown: bool,
        exception: Local<Value>,
    ) {
        ((**(this as *const *const DebugDelegateVtable)).breakpoint_condition_evaluated)(
            this,
            rt::same_bytes(context),
            breakpoint_id,
            exception_thrown,
            rt::same_bytes(exception),
        )
    }

    /// Called every time a breakpoint condition is evaluated. This method is
    /// called before `break_program_requested` if the condition is truthy.
    #[inline]
    pub unsafe fn breakpoint_condition_evaluated(
        this: *mut Self,
        context: Local<Context>,
        breakpoint_id: i32,
        exception_thrown: bool,
        exception: Local<Value>,
    ) {
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugDelegateVtable {
    pub destroy: unsafe fn(*mut DebugDelegate),
    pub delete: unsafe fn(*mut DebugDelegate),
    pub script_compiled: unsafe fn(*mut DebugDelegate, usize, bool),
    pub break_program_requested: unsafe fn(*mut DebugDelegate, usize, *const vector<i32, allocator<i32>>, u32),
    pub break_on_instrumentation: unsafe fn(*mut DebugDelegate, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut DebugDelegate, usize, usize, usize, bool, u32),
    pub is_function_blackboxed: unsafe fn(*mut DebugDelegate, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut DebugDelegate, usize, i32, i32) -> bool,
    pub should_enter_function: unsafe fn(*mut DebugDelegate, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut DebugDelegate, usize, i32, bool, usize),
}

pub static DEBUG_DELEGATE_VTABLE: rt::Const<(rt::VTable<DebugDelegateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugDelegateVtable {
        destroy: DebugDelegate::destroy,
        delete: |p0| unsafe {
            DebugDelegate::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        script_compiled: |p0, p1, p2| unsafe { DebugDelegate::script_compiled(p0, rt::same_bytes(p1), p2) },
        break_program_requested: |p0, p1, p2, p3| unsafe {
            DebugDelegate::break_program_requested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
        },
        break_on_instrumentation: |p0, p1, p2| unsafe {
            DebugDelegate::break_on_instrumentation(p0, rt::same_bytes(p1), p2) as i32
        },
        exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
            DebugDelegate::exception_thrown(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                ExceptionType::from_raw(p5),
            )
        },
        is_function_blackboxed: |p0, p1, p2, p3| unsafe {
            DebugDelegate::is_function_blackboxed(p0, rt::same_bytes(p1), p2, p3)
        },
        should_be_skipped: |p0, p1, p2, p3| unsafe { DebugDelegate::should_be_skipped(p0, rt::same_bytes(p1), p2, p3) },
        should_enter_function: |p0, p1, p2, p3| unsafe {
            DebugDelegate::should_enter_function(p0, rt::same_bytes(p1), p2, p3)
        },
        breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
            DebugDelegate::breakpoint_condition_evaluated(p0, rt::same_bytes(p1), p2, p3, rt::same_bytes(p4))
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncEventDelegate {
    pub vptr: *const rt::Table,
}

impl AsyncEventDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(ASYNC_EVENT_DELEGATE_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn async_event_occurred(
        this: *mut Self,
        type_: DebugAsyncActionType,
        id: i32,
        is_blackboxed: bool,
        skip_frame_count: i32,
    ) {
        ((**(this as *const *const AsyncEventDelegateVtable)).async_event_occurred)(
            this,
            type_ as u32,
            id,
            is_blackboxed,
            skip_frame_count,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncEventDelegateVtable {
    pub destroy: unsafe fn(*mut AsyncEventDelegate),
    pub delete: unsafe fn(*mut AsyncEventDelegate),
    pub async_event_occurred: unsafe fn(*mut AsyncEventDelegate, u32, i32, bool, i32),
}

pub static ASYNC_EVENT_DELEGATE_VTABLE: rt::Const<(rt::VTable<AsyncEventDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncEventDelegateVtable {
            destroy: AsyncEventDelegate::destroy,
            delete: |p0| unsafe {
                AsyncEventDelegate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            async_event_occurred: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        },
    },));

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    StringToLowerCase,
}

/// Native wrapper around v8::internal::JSGeneratorObject object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorObject {
    pub _empty: u8,
}

/// Provide API layer between inspector and code coverage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Coverage {
    pub coverage: shared_ptr<debug_coverage::Coverage>,
}

impl Coverage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<debug_coverage::Coverage>>::destroy(&raw mut (*this).coverage);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageBlockData {
    pub block: *mut CoverageBlock,
    pub coverage: shared_ptr<debug_coverage::Coverage>,
}

impl CoverageBlockData {
    #[inline]
    pub unsafe fn new(block: *mut CoverageBlock, mut coverage: shared_ptr<debug_coverage::Coverage>) -> Self {
        let _coverage = rt::guard(&raw mut coverage);
        Self { block, coverage: <shared_ptr<debug_coverage::Coverage>>::new_move(&raw mut coverage) }
    }
}

impl rt::Destroy for CoverageBlockData {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageBlockData) { CoverageBlockData::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageFunctionData {
    pub function: *mut CoverageFunction,
    pub coverage: shared_ptr<debug_coverage::Coverage>,
}

impl CoverageFunctionData {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).function = (*other).function;
        <shared_ptr<debug_coverage::Coverage>>::assign_move(&raw mut (*this).coverage, &raw mut (*other).coverage);
        this
    }

    #[inline]
    pub unsafe fn new(function: *mut CoverageFunction, mut coverage: shared_ptr<debug_coverage::Coverage>) -> Self {
        let _coverage = rt::guard(&raw mut coverage);
        Self { function, coverage: <shared_ptr<debug_coverage::Coverage>>::new_move(&raw mut coverage) }
    }
}

impl rt::Destroy for CoverageFunctionData {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageFunctionData) { CoverageFunctionData::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageScriptData {
    pub script: *mut CoverageScript,
    pub coverage: shared_ptr<debug_coverage::Coverage>,
}

impl rt::Destroy for CoverageScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageScriptData) { CoverageScriptData::destroy(this) }
}

impl CoverageBlockData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<debug_coverage::Coverage>>::destroy(&raw mut (*this).coverage);
    }
}

impl CoverageFunctionData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<debug_coverage::Coverage>>::destroy(&raw mut (*this).coverage);
    }
}

impl CoverageScriptData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<debug_coverage::Coverage>>::destroy(&raw mut (*this).coverage);
    }
}

impl Coverage {
    #[inline]
    pub unsafe fn new(mut coverage: shared_ptr<debug_coverage::Coverage>) -> Self {
        let _coverage = rt::guard(&raw mut coverage);
        Self { coverage: <shared_ptr<debug_coverage::Coverage>>::new_move(&raw mut coverage) }
    }
}

impl rt::Destroy for Coverage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Coverage) { Coverage::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeIterator {
    pub vptr: *const rt::Table,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScopeIteratorScopeType {
    ScopeTypeGlobal = 0,
    ScopeTypeLocal,
    ScopeTypeWith,
    ScopeTypeClosure,
    ScopeTypeCatch,
    ScopeTypeBlock,
    ScopeTypeScript,
    ScopeTypeEval,
    ScopeTypeModule,
    ScopeTypeWasmExpressionStack,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScopeIteratorVariableInfo {
    /// The scope does not declare any variables.
    Empty,
    /// The scope declares variables, but none of their values are available.
    AllUnavailable,
    /// The scope declares at least one variable with an available value.
    Available,
}

impl ScopeIterator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(SCOPE_ITERATOR_VTABLE) } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ScopeIteratorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl ScopeIteratorScopeType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::ScopeTypeWasmExpressionStack as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ScopeIteratorVariableInfo {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Empty as i32 || number > Self::Available as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ScopeIterator {
    #[inline(always)]
    pub unsafe fn done(this: *mut Self) -> bool { ((**(this as *const *const ScopeIteratorVtable)).done)(this) }

    #[inline(always)]
    pub unsafe fn advance(this: *mut Self) { ((**(this as *const *const ScopeIteratorVtable)).advance)(this) }

    #[inline(always)]
    pub unsafe fn get_type(this: *mut Self) -> ScopeIteratorScopeType {
        ScopeIteratorScopeType::from_raw(((**(this as *const *const ScopeIteratorVtable)).get_type)(this))
    }

    #[inline(always)]
    pub unsafe fn get_object(this: *mut Self) -> Local<Object> {
        ((**(this as *const *const ScopeIteratorVtable)).get_object)(this)
    }

    #[inline(always)]
    pub unsafe fn get_function_debug_name(this: *mut Self) -> Local<Value> {
        ((**(this as *const *const ScopeIteratorVtable)).get_function_debug_name)(this)
    }

    #[inline(always)]
    pub unsafe fn get_script_id(this: *mut Self) -> i32 {
        ((**(this as *const *const ScopeIteratorVtable)).get_script_id)(this)
    }

    #[inline(always)]
    pub unsafe fn has_location_info(this: *mut Self) -> bool {
        ((**(this as *const *const ScopeIteratorVtable)).has_location_info)(this)
    }

    #[inline(always)]
    pub unsafe fn get_start_location(this: *mut Self) -> Location {
        ((**(this as *const *const ScopeIteratorVtable)).get_start_location)(this)
    }

    #[inline(always)]
    pub unsafe fn get_end_location(this: *mut Self) -> Location {
        ((**(this as *const *const ScopeIteratorVtable)).get_end_location)(this)
    }

    /// Whether the scope declares any variables and whether their values are
    /// available.
    #[inline(always)]
    pub unsafe fn get_variable_info(this: *mut Self) -> ScopeIteratorVariableInfo {
        ScopeIteratorVariableInfo::from_raw(((**(this as *const *const ScopeIteratorVtable)).get_variable_info)(this))
    }

    #[inline(always)]
    pub unsafe fn set_variable_value(this: *mut Self, name: Local<String>, value: Local<Value>) -> bool {
        ((**(this as *const *const ScopeIteratorVtable)).set_variable_value)(
            this,
            rt::same_bytes(name),
            rt::same_bytes(value),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeIteratorVtable {
    pub destroy: unsafe fn(*mut ScopeIterator),
    pub delete: unsafe fn(*mut ScopeIterator),
    pub done: unsafe fn(*mut ScopeIterator) -> bool,
    pub advance: unsafe fn(*mut ScopeIterator),
    pub get_type: unsafe fn(*mut ScopeIterator) -> u32,
    pub get_object: unsafe fn(*mut ScopeIterator) -> Local<Object>,
    pub get_function_debug_name: unsafe fn(*mut ScopeIterator) -> Local<Value>,
    pub get_script_id: unsafe fn(*mut ScopeIterator) -> i32,
    pub has_location_info: unsafe fn(*mut ScopeIterator) -> bool,
    pub get_start_location: unsafe fn(*mut ScopeIterator) -> Location,
    pub get_end_location: unsafe fn(*mut ScopeIterator) -> Location,
    pub get_variable_info: unsafe fn(*mut ScopeIterator) -> i32,
    pub set_variable_value: unsafe fn(*mut ScopeIterator, usize, usize) -> bool,
}

pub static SCOPE_ITERATOR_VTABLE: rt::Const<(rt::VTable<ScopeIteratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScopeIteratorVtable {
        destroy: ScopeIterator::destroy,
        delete: |p0| unsafe {
            ScopeIterator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        done: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        get_type: |p0| rt::pure_virtual(),
        get_object: |p0| rt::pure_virtual(),
        get_function_debug_name: |p0| rt::pure_virtual(),
        get_script_id: |p0| rt::pure_virtual(),
        has_location_info: |p0| rt::pure_virtual(),
        get_start_location: |p0| rt::pure_virtual(),
        get_end_location: |p0| rt::pure_virtual(),
        get_variable_info: |p0| rt::pure_virtual(),
        set_variable_value: |p0, p1, p2| rt::pure_virtual(),
    },
},));

rt::forward!(ScopeIterator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIterator {
    pub vptr: *const rt::Table,
}

impl StackTraceIterator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(STACK_TRACE_ITERATOR_VTABLE) } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StackTraceIteratorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIteratorVtable {
    pub destroy: unsafe fn(*mut StackTraceIterator),
    pub delete: unsafe fn(*mut StackTraceIterator),
    pub done: unsafe fn(*const StackTraceIterator) -> bool,
    pub advance: unsafe fn(*mut StackTraceIterator),
    pub get_context_id: unsafe fn(*const StackTraceIterator) -> i32,
    pub get_receiver: unsafe fn(*const StackTraceIterator) -> MaybeLocal<Value>,
    pub get_return_value: unsafe fn(*const StackTraceIterator) -> Local<Value>,
    pub get_function_debug_name: unsafe fn(*const StackTraceIterator) -> Local<String>,
    pub get_script: unsafe fn(*const StackTraceIterator) -> Local<Script>,
    pub get_source_location: unsafe fn(*const StackTraceIterator) -> Location,
    pub get_function_location: unsafe fn(*const StackTraceIterator) -> Location,
    pub get_function: unsafe fn(*const StackTraceIterator) -> Local<Function>,
    pub get_scope_iterator:
        unsafe fn(*const StackTraceIterator) -> unique_ptr<ScopeIterator, default_delete<ScopeIterator>>,
    pub can_be_restarted: unsafe fn(*const StackTraceIterator) -> bool,
    pub evaluate: unsafe fn(*mut StackTraceIterator, usize, bool, i32) -> MaybeLocal<Value>,
}

pub static STACK_TRACE_ITERATOR_VTABLE: rt::Const<(rt::VTable<StackTraceIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StackTraceIteratorVtable {
            destroy: StackTraceIterator::destroy,
            delete: |p0| unsafe {
                StackTraceIterator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            done: |p0| rt::pure_virtual(),
            advance: |p0| rt::pure_virtual(),
            get_context_id: |p0| rt::pure_virtual(),
            get_receiver: |p0| rt::pure_virtual(),
            get_return_value: |p0| rt::pure_virtual(),
            get_function_debug_name: |p0| rt::pure_virtual(),
            get_script: |p0| rt::pure_virtual(),
            get_source_location: |p0| rt::pure_virtual(),
            get_function_location: |p0| rt::pure_virtual(),
            get_function: |p0| rt::pure_virtual(),
            get_scope_iterator: |p0| rt::pure_virtual(),
            can_be_restarted: |p0| rt::pure_virtual(),
            evaluate: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

rt::forward!(StackTraceIterator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NativeAccessorType {
    None_ = 0,
    HasGetter = 1 << 0,
    HasSetter = 1 << 1,
    IsValueUnavailable = 1 << 2,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EvaluateGlobalMode {
    Default,
    DisableBreaks,
    DisableBreaksAndThrowOnSideEffect,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostponeInterruptsScope {
    pub scope: unique_ptr<
        interrupts_scope::PostponeInterruptsScope,
        default_delete<interrupts_scope::PostponeInterruptsScope>,
    >,
}

impl rt::Destroy for PostponeInterruptsScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PostponeInterruptsScope) { PostponeInterruptsScope::destroy(this) }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct DisallowGarbageCollectionScope {
    pub internal: [i8; Internals::DISALLOW_GARBAGE_COLLECTION_SIZE as usize],
}

impl rt::Destroy for DisallowGarbageCollectionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowGarbageCollectionScope) { DisallowGarbageCollectionScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableBreakScope {
    pub scope: unique_ptr<DisableBreak, default_delete<DisableBreak>>,
}

impl rt::Destroy for DisableBreakScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableBreakScope) { DisableBreakScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SideEffectCheckScope {
    pub isolate: *mut Isolate,
    pub disable_break_scope: unique_ptr<DisableBreak, default_delete<DisableBreak>>,
}

impl rt::Destroy for SideEffectCheckScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SideEffectCheckScope) { SideEffectCheckScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronTable {
    pub _empty: u8,
}

/// Pairs of accessors.
///
/// In the case of private accessors, getters and setters are either null or
/// Functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorPair {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor {
    pub bits: u8,
    pub value: Local<Value>,
    pub get: Local<Value>,
    pub set: Local<Value>,
}

impl PropertyDescriptor {
    #[inline(always)]
    pub unsafe fn enumerable(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_enumerable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_enumerable(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_enumerable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 1, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn configurable(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_configurable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 2, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_configurable(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_configurable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 3, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn writable(&self) -> bool { rt::bits_get(&raw const self.bits, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_writable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 4, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_writable(&self) -> bool { rt::bits_get(&raw const self.bits, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_writable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 5, 1, value as u8) }
}

impl PropertyDescriptor {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { bits: 0, value: Local::<Value>::new(), get: Local::<Value>::new(), set: Local::<Value>::new() }
    }
}

rt::forward!(PropertyDescriptor as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyIterator {
    pub vptr: *const rt::Table,
}

impl PropertyIterator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(PROPERTY_ITERATOR_VTABLE) } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PropertyIteratorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyIteratorVtable {
    pub destroy: unsafe fn(*mut PropertyIterator),
    pub delete: unsafe fn(*mut PropertyIterator),
    pub done: unsafe fn(*const PropertyIterator) -> bool,
    pub advance: unsafe fn(*mut PropertyIterator) -> Maybe<bool>,
    pub name: unsafe fn(*const PropertyIterator) -> Local<Name>,
    pub is_native_accessor: unsafe fn(*mut PropertyIterator) -> bool,
    pub has_native_getter: unsafe fn(*mut PropertyIterator) -> bool,
    pub has_native_setter: unsafe fn(*mut PropertyIterator) -> bool,
    pub attributes: unsafe fn(*mut PropertyIterator) -> Maybe<u32>,
    pub descriptor: unsafe fn(*mut PropertyIterator) -> Maybe<PropertyDescriptor>,
    pub is_own: unsafe fn(*mut PropertyIterator) -> bool,
    pub is_array_index: unsafe fn(*mut PropertyIterator) -> bool,
}

pub static PROPERTY_ITERATOR_VTABLE: rt::Const<(rt::VTable<PropertyIteratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PropertyIteratorVtable {
        destroy: PropertyIterator::destroy,
        delete: |p0| unsafe {
            PropertyIterator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        done: |p0| rt::pure_virtual(),
        advance: |p0| rt::pure_virtual(),
        name: |p0| rt::pure_virtual(),
        is_native_accessor: |p0| rt::pure_virtual(),
        has_native_getter: |p0| rt::pure_virtual(),
        has_native_setter: |p0| rt::pure_virtual(),
        attributes: |p0| rt::pure_virtual(),
        descriptor: |p0| rt::pure_virtual(),
        is_own: |p0| rt::pure_virtual(),
        is_array_index: |p0| rt::pure_virtual(),
    },
},));

rt::forward!(PropertyIterator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmValueObject {
    pub _empty: u8,
}

pub unsafe fn set_context_id(context: Local<Context>, id: i32) {
    let v8_context = Utils::open_direct_handle_context(Local::<Context>::deref(&raw const context));
    let i_isolate = Isolate::Current();
    Utils::api_check(
        !Isolate::serializer_enabled(i_isolate),
        c"v8::debug::SetContextId".as_ptr(),
        c"Cannot set debug context ID while creating a snapshot".as_ptr(),
    );
    contexts::Context::set_debug_context_id(
        v8_context.arrow().arrow().arrow() as *mut contexts::Context,
        TaggedUnion::<Union<Smi, Undefined>, TaggedObject>::from_tagged_smi(Smi::from_int(id)),
    );
}

pub unsafe fn get_context_id(context: Local<Context>) -> i32 {
    let v8_context = Utils::open_direct_handle_context(Local::<Context>::deref(&raw const context));
    let value =
        contexts::Context::debug_context_id(v8_context.arrow().arrow().arrow() as *const contexts::Context).base;
    if is_smi_object(value) { Smi::to_int(value) } else { 0 }
}

pub unsafe fn set_inspector(isolate: *mut v8_isolate::Isolate, inspector: *mut V8Inspector) {
    let i_isolate = isolate as *mut Isolate;
    // Setting a passive V8Inspector pointer is allowed during snapshot creation
    // (e.g. Blink's v8_context_snapshot_generator creates MainThreadDebugger).
    // It does not allocate global/eternal handles or activate Debug.
    if inspector.is_null() {
        Isolate::set_inspector(i_isolate, std::ptr::null_mut::<V8Inspector>());
    } else {
        Isolate::set_inspector(i_isolate, inspector);
    }
}

pub unsafe fn get_inspector(isolate: *mut v8_isolate::Isolate) -> *mut V8Inspector {
    let i_isolate = isolate as *mut Isolate;
    Isolate::inspector(i_isolate)
}

pub unsafe fn get_bigint_string_presentation_handle(
    i_isolate: *mut Isolate,
    i_bigint: DirectHandle<BigInt>,
) -> Handle<string::String> {
    // For large BigInts computing the decimal string representation
    // can take a long time, so we go with hexadecimal in that case.
    let mut radix: i32 =
        if BigInt::words64_count(i_bigint.arrow().arrow().arrow()) > (100i32 * 1000) as u32 { 16 } else { 10 };
    let mut string_value = Handle::<string::String>::new();
    {
        rt::object!(try_catch = TryCatch::construct(i_isolate as *mut v8_isolate::Isolate));
        if !BigInt::to_string(i_isolate, i_bigint, radix, ShouldThrow::DontThrow).to_handle(&raw mut string_value) {
            // If ToString was interrupted by a termination request, clear the
            // internal termination exception from V8 so subsequent allocations do
            // not fail, but re-arm the stack guard so that termination will be
            // delivered at the next interrupt check. Reset the local TryCatch so
            // its destructor does not propagate the cleared termination to an
            // enclosing TryCatch handler.
            if Isolate::is_execution_terminating(i_isolate) {
                Isolate::clear_internal_exception(i_isolate);
                StackGuard::request_terminate_execution(Isolate::stack_guard(i_isolate));
            }
            TryCatch::reset(try_catch);
            // Retry with radix 16. Power-of-two radix conversion in the bigint
            // processor uses the linear base-case algorithm which does not check
            // interrupt_requested() and therefore cannot be interrupted.
            radix = 16;
            if !BigInt::to_string(i_isolate, i_bigint, radix, ShouldThrow::DontThrow).to_handle(&raw mut string_value) {
                return Handle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                    Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                ));
            }
        }
    }
    if radix == 16 {
        if BigInt::is_negative(i_bigint.arrow().arrow().arrow()) {
            string_value = FactoryBase::<Factory>::new_cons_string_left_handle(
                Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                    c"-0x".as_ptr(),
                    AllocationType::Young,
                ),
                Factory::new_proper_sub_string(
                    Isolate::factory(i_isolate),
                    DirectHandle::<string::String>::from_handle(string_value),
                    1,
                    string::String::length(string_value.arrow().arrow()),
                ),
                AllocationType::Young,
            )
            .to_handle_checked();
        } else {
            string_value = FactoryBase::<Factory>::new_cons_string_left_handle(
                Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                    c"0x".as_ptr(),
                    AllocationType::Young,
                ),
                string_value,
                AllocationType::Young,
            )
            .to_handle_checked();
        }
    }
    string_value
}

pub unsafe fn get_bigint_string_value(
    isolate: *mut v8_isolate::Isolate,
    bigint: Local<v8_primitive::BigInt>,
) -> Local<String> {
    let i_isolate = isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    let i_bigint = Utils::open_direct_handle_bigint(Local::<v8_primitive::BigInt>::deref(&raw const bigint));
    let string_value =
        DirectHandle::<string::String>::from_handle(get_bigint_string_presentation_handle(i_isolate, i_bigint));
    Utils::to_local_string(string_value)
}

pub unsafe fn get_bigint_description(
    isolate: *mut v8_isolate::Isolate,
    bigint: Local<v8_primitive::BigInt>,
) -> Local<String> {
    let i_isolate = isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    let i_bigint = Utils::open_direct_handle_bigint(Local::<v8_primitive::BigInt>::deref(&raw const bigint));
    let string_value = get_bigint_string_presentation_handle(i_isolate, i_bigint);
    let description = DirectHandle::<string::String>::from_handle(
        FactoryBase::<Factory>::new_cons_string_string(
            Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            string_value,
            FactoryBase::<Factory>::n_string_2::<Isolate>(Isolate::factory(i_isolate) as *mut FactoryBase<Factory>),
            AllocationType::Young,
        )
        .to_handle_checked(),
    );
    Utils::to_local_string(description)
}

/// Returns a debug string representation of the date.
pub unsafe fn get_date_description(date: Local<Date>) -> Local<String> {
    let receiver = Utils::open_direct_handle_object(Local::<Date>::deref(&raw const date) as *const Object);
    let jsdate = cast::<DirectHandle<JSReceiver>, DirectHandle<JSDate>, JSDate, JSReceiver>(receiver);
    let i_isolate = Isolate::Current();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    rt::object!(SmallVector<i8, 128>, buffer = to_date_string(JSDate::value(jsdate.arrow().arrow().arrow()), Isolate::date_cache(i_isolate), ToDateStringMode::LocalDateAndTime));
    Utils::to_local::<string::String, String>(
        Factory::new_string_from_utf8(
            Isolate::factory(i_isolate),
            string_view::with_s(<SmallVector<i8, 128>>::data_mut(buffer), <SmallVector<i8, 128>>::size(buffer)),
            AllocationType::Young,
        )
        .to_handle_checked(),
    )
}

pub unsafe fn get_function_description(function: Local<Function>) -> Local<String> {
    let receiver = Utils::open_handle_function(Local::<Function>::deref(&raw const function));
    let i_isolate = Isolate::Current();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    if is_js_bound_function_heap_object(receiver.deref().base) {
        return Utils::to_local_string(JSBoundFunction::to_string(
            i_isolate,
            DirectHandle::<JSBoundFunction>::from_handle(cast::<
                Handle<JSReceiver>,
                Handle<JSBoundFunction>,
                JSBoundFunction,
                JSReceiver,
            >(receiver)),
        ));
    }
    if is_js_function_heap_object(receiver.deref().base) {
        let js_function = cast::<Handle<JSReceiver>, Handle<JSFunction>, JSFunction, JSReceiver>(receiver);
        if SharedFunctionInfo::has_wasm_exported_function_data(
            JSFunction::shared(js_function.arrow().arrow()).arrow(),
            IsolateForSandbox::new::<Isolate>(i_isolate),
        ) {
            let function_data = DirectHandle::<WasmExportedFunctionData>::with_object(
                SharedFunctionInfo::wasm_exported_function_data(
                    JSFunction::shared(js_function.arrow().arrow()).arrow(),
                ),
                i_isolate,
            );
            let func_index = WasmExportedFunctionData::function_index(function_data.arrow().arrow().arrow());
            let instance_data = DirectHandle::<WasmTrustedInstanceData>::with_object(
                WasmExportedFunctionData::instance_data(function_data.arrow().arrow().arrow()),
                i_isolate,
            );
            let debug_name = get_wasm_function_debug_name(i_isolate, instance_data, func_index as u32);
            rt::local!(builder = IncrementalStringBuilder::construct(i_isolate));
            IncrementalStringBuilder::append_c_string_literal::<10, 10>(builder, rt::literal(b"function \0"));
            IncrementalStringBuilder::append_string_string(builder, debug_name);
            IncrementalStringBuilder::append_c_string_literal::<21, 21>(
                builder,
                rt::literal(b"() { [native code] }\0"),
            );
            return Utils::to_local_string(
                IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
            );
        }
        let mut fun_str = DirectHandle::<string::String>::new();
        if JSFunction::to_string(
            i_isolate,
            DirectHandle::<JSFunction>::from_handle(js_function),
            ShouldThrow::DontThrow,
        )
        .to_handle(&raw mut fun_str)
        {
            return Utils::to_local_string(fun_str);
        }
    }
    Utils::to_local::<InternalizedString, String>(FactoryBase::<Factory>::function_native_code_string::<Isolate>(
        Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
    ))
}

pub unsafe fn set_break_on_next_function_call(isolate: *mut v8_isolate::Isolate) {
    let i_isolate = isolate as *mut Isolate;
    Debug::set_break_on_next_function_call(Isolate::debug(i_isolate));
}

pub unsafe fn clear_break_on_next_function_call(isolate: *mut v8_isolate::Isolate) {
    let i_isolate = isolate as *mut Isolate;
    Debug::clear_break_on_next_function_call(Isolate::debug(i_isolate));
}

/// Returns array of internal properties specific to the value type. Result has
/// the following format: [<name>, <value>,...,<name>, <value>]. Result array
/// will be allocated in the current context.
pub unsafe fn get_internal_properties(v8_isolate: *mut v8_isolate::Isolate, value: Local<Value>) -> MaybeLocal<Array> {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    let val = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const value) as *const Data);
    let mut result = DirectHandle::<JSArray>::new();
    if !Runtime::get_internal_properties(isolate, val).to_handle_direct_handle(&raw mut result) {
        return MaybeLocal::new();
    }
    MaybeLocal::from_local(Utils::to_local_js_array(result))
}

pub unsafe fn for_each_context_local(
    isolate: *mut Isolate,
    context: DirectHandle<contexts::Context>,
    var_mode_filter: *const function,
    flag_filter: *const function_3<u8>,
    context_local_it: *const function_41,
) {
    let scope_info =
        DirectHandle::<ScopeInfo>::with_object(contexts::Context::scope_info(context.arrow().arrow().arrow()), isolate);
    let range = ScopeInfo::iterate_local_names(scope_info);
    let mut begin = LocalNamesRange::<DirectHandle<ScopeInfo>>::begin(&raw const range);
    let end = LocalNamesRange::<DirectHandle<ScopeInfo>>::end(&raw const range);
    while ne::<DirectHandle<ScopeInfo>>(begin, end) {
        'next: {
            let it = LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::deref(&raw const begin);
            let name = Handle::<string::String>::with_object(
                LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::name(it),
                isolate,
            );
            let mode = ScopeInfo::context_local_mode(
                scope_info.arrow().arrow().arrow(),
                LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::index(it),
            );
            if !function::call(var_mode_filter, mode) {
                break 'next;
            }
            let flag = ScopeInfo::context_local_is_static_flag(
                scope_info.arrow().arrow().arrow(),
                LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::index(it),
            );
            if !<function_3<u8>>::call_fn(flag_filter, flag) {
                break 'next;
            }
            let context_index = ScopeInfo::context_header_length(scope_info.arrow().arrow().arrow())
                .wrapping_add(LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::index(it));
            let slot_value = Handle::<objects::Object>::with_object_object(
                contexts::Context::get_no_cell(context.arrow().arrow().arrow(), context_index),
                isolate,
            );
            function_41::call(context_local_it, mode, name, slot_value);
        }
        LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::inc(&raw mut begin);
    }
}

pub unsafe fn get_private_members(
    context: Local<Context>,
    object: Local<Object>,
    filter: i32,
    mut names_out: *mut LocalVector<Value>,
    mut values_out: *mut LocalVector<Value>,
) -> bool {
    let isolate = Isolate::Current();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    let include_methods = (filter & private_member_filter::PRIVATE_METHODS) != 0;
    let include_fields = (filter & private_member_filter::PRIVATE_FIELDS) != 0;
    let include_accessors = (filter & private_member_filter::PRIVATE_ACCESSORS) != 0;
    let include_methods_or_accessors = include_methods || include_accessors;
    let var_mode_filter: Option<unsafe fn(u8) -> bool> = if include_methods {
        if include_accessors {
            Some(is_private_method_or_accessor_variable_mode_plain)
        } else {
            Some(is_private_method_variable_mode_plain)
        }
    } else {
        Some(is_private_accessor_variable_mode_plain)
    };
    let instance_filter = GetPrivateMembersClosure { _empty: 0 };
    let static_filter = GetPrivateMembersClosure_2 { _empty: 0 };
    let receiver = Utils::open_direct_handle_object(Local::<Object>::deref(&raw const object));
    let key_filter = PRIVATE_NAMES_ONLY;
    let mut keys = DirectHandle::<FixedArray>::new();
    if !KeyAccumulator::get_keys_isolate(
        isolate,
        receiver,
        KeyCollectionMode::OwnOnly,
        key_filter,
        GetKeysConversion::ConvertToString,
        false,
        false,
    )
    .to_direct_handle(&raw mut keys)
    {
        return false;
    }
    // Estimate number of private fields and private instance methods/accessors.
    let mut private_entries_count: i32 = 0;
    let count_private_entry = GetPrivateMembersClosure_3 { private_entries_count: &raw mut private_entries_count };
    let keys_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
        keys.arrow().arrow().arrow() as *const FixedArrayBase
    ));
    for i in 0..keys_len {
        // Exclude the private brand symbols.
        let key = DirectHandle::<Symbol>::with_object(
            cast::<TaggedObject, Tagged<Symbol>, Symbol, objects::Object>(
                <TaggedArrayBase<FixedArray, objects::Object>>::get(
                    keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, objects::Object>,
                    i,
                ),
            ),
            isolate,
        );
        if Symbol::is_private_brand(key.arrow().arrow().arrow()) {
            if include_methods_or_accessors {
                let mut value = DirectHandle::<objects::Object>::new();
                if !objects::Object::get_property_isolate(
                    isolate,
                    DirectHandle::<JSAny>::from_direct_handle_js_receiver(receiver),
                    DirectHandle::<name::Name>::from_direct_handle_symbol(key),
                )
                .to_direct_handle(&raw mut value)
                {
                    return false;
                }
                let value_context = DirectHandle::<contexts::Context>::with_object(
                    cast::<TaggedObject, Tagged<contexts::Context>, contexts::Context, objects::Object>(
                        value.deref_object(),
                    ),
                    isolate,
                );
                {
                    rt::temp!(t, function);
                    rt::temp!(t_2, function_3<u8>);
                    rt::temp!(t_3, function_41);
                    function::construct(t.p(), var_mode_filter);
                    for_each_context_local(
                        isolate,
                        value_context,
                        t.live(),
                        {
                            <function_3<u8>>::construct_2::<GetPrivateMembersClosure>(t_2.p(), instance_filter);
                            t_2.live()
                        },
                        {
                            function_41::construct::<GetPrivateMembersClosure_3>(t_3.p(), count_private_entry);
                            t_3.live()
                        },
                    );
                }
            }
        } else if include_fields {
            private_entries_count = private_entries_count.wrapping_add(1);
        }
    }
    // Estimate number of static private methods/accessors for classes.
    let mut has_static_private_methods_or_accessors = false;
    if include_methods_or_accessors {
        if is_js_function_heap_object(receiver.deref().base) {
            let func = DirectHandle::<JSFunction>::with_object(
                cast::<Tagged<JSReceiver>, Tagged<JSFunction>, JSFunction, JSReceiver>(receiver.deref()),
                isolate,
            );
            let shared = DirectHandle::<SharedFunctionInfo>::with_object(
                JSFunction::shared(func.arrow().arrow().arrow()),
                isolate,
            );
            if SharedFunctionInfo::is_class_constructor(shared.arrow().arrow().arrow())
                && SharedFunctionInfo::has_static_private_methods_or_accessors(shared.arrow().arrow().arrow())
            {
                has_static_private_methods_or_accessors = true;
                let func_context = DirectHandle::<contexts::Context>::with_object(
                    JSFunction::context(func.arrow().arrow().arrow()),
                    isolate,
                );
                {
                    rt::temp!(t, function);
                    rt::temp!(t_2, function_3<u8>);
                    rt::temp!(t_3, function_41);
                    function::construct(t.p(), var_mode_filter);
                    for_each_context_local(
                        isolate,
                        func_context,
                        t.live(),
                        {
                            <function_3<u8>>::construct_2::<GetPrivateMembersClosure_2>(t_2.p(), static_filter);
                            t_2.live()
                        },
                        {
                            function_41::construct::<GetPrivateMembersClosure_3>(t_3.p(), count_private_entry);
                            t_3.live()
                        },
                    );
                }
            }
        }
    }
    LocalVector::<Value>::reserve(names_out, private_entries_count as usize);
    LocalVector::<Value>::reserve(values_out, private_entries_count as usize);
    let add_private_entry =
        GetPrivateMembersClosure_4 { names_out: &raw mut names_out, values_out: &raw mut values_out };
    if has_static_private_methods_or_accessors {
        let receiver_context = DirectHandle::<contexts::Context>::with_object(
            JSFunction::context(
                cast::<Tagged<JSReceiver>, Tagged<JSFunction>, JSFunction, JSReceiver>(receiver.deref()).arrow(),
            ),
            isolate,
        );
        {
            rt::temp!(t, function);
            rt::temp!(t_2, function_3<u8>);
            rt::temp!(t_3, function_41);
            function::construct(t.p(), var_mode_filter);
            for_each_context_local(
                isolate,
                receiver_context,
                t.live(),
                {
                    <function_3<u8>>::construct_2::<GetPrivateMembersClosure_2>(t_2.p(), static_filter);
                    t_2.live()
                },
                {
                    function_41::construct::<GetPrivateMembersClosure_4>(t_3.p(), add_private_entry);
                    t_3.live()
                },
            );
        }
    }
    for i in 0..keys_len {
        let obj_key = DirectHandle::<objects::Object>::with_object_object(
            <TaggedArrayBase<FixedArray, objects::Object>>::get(
                keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, objects::Object>,
                i,
            ),
            isolate,
        );
        let key = DirectHandle::<Symbol>::with_object(
            cast::<TaggedObject, Tagged<Symbol>, Symbol, objects::Object>(obj_key.deref_object()),
            isolate,
        );
        check!(Symbol::is_any_private_name(key.arrow().arrow().arrow()), c"key->is_any_private_name()");
        let mut value = DirectHandle::<objects::Object>::new();
        if !objects::Object::get_property_isolate(
            isolate,
            DirectHandle::<JSAny>::from_direct_handle_js_receiver(receiver),
            DirectHandle::<name::Name>::from_direct_handle_symbol(key),
        )
        .to_direct_handle(&raw mut value)
        {
            return false;
        }
        if Symbol::is_private_brand(key.arrow().arrow().arrow()) {
            if include_methods_or_accessors {
                let value_context = DirectHandle::<contexts::Context>::with_object(
                    cast::<TaggedObject, Tagged<contexts::Context>, contexts::Context, objects::Object>(
                        value.deref_object(),
                    ),
                    isolate,
                );
                {
                    rt::temp!(t, function);
                    rt::temp!(t_2, function_3<u8>);
                    rt::temp!(t_3, function_41);
                    function::construct(t.p(), var_mode_filter);
                    for_each_context_local(
                        isolate,
                        value_context,
                        t.live(),
                        {
                            <function_3<u8>>::construct_2::<GetPrivateMembersClosure>(t_2.p(), instance_filter);
                            t_2.live()
                        },
                        {
                            function_41::construct::<GetPrivateMembersClosure_4>(t_3.p(), add_private_entry);
                            t_3.live()
                        },
                    );
                }
            }
        } else if include_fields {
            // Private fields
            let name = DirectHandle::<string::String>::with_object(
                cast::<
                    TaggedUnion<Union<string::String, Undefined>>,
                    Tagged<string::String>,
                    string::String,
                    Union<string::String, Undefined>,
                >(Symbol::description(
                    cast::<Tagged<Symbol>, Tagged<Symbol>, Symbol, Symbol>(key.deref()).arrow(),
                )),
                isolate,
            );
            LocalVector::<Value>::push_back(names_out, Local::<Value>::from_local(Utils::to_local_string(name)));
            LocalVector::<Value>::push_back(values_out, Utils::to_local_object(value));
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPrivateMembersClosure {
    pub _empty: u8,
}

impl GetPrivateMembersClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: IsStaticFlag) -> bool { matches!(flag, IsStaticFlag::NotStatic) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPrivateMembersClosure_2 {
    pub _empty: u8,
}

impl GetPrivateMembersClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: IsStaticFlag) -> bool { matches!(flag, IsStaticFlag::Static) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPrivateMembersClosure_3 {
    pub private_entries_count: *mut i32,
}

impl GetPrivateMembersClosure_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mode: VariableMode,
        p2: DirectHandle<string::String>,
        p3: DirectHandle<objects::Object>,
    ) {
        *(*this).private_entries_count = (*(*this).private_entries_count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPrivateMembersClosure_4 {
    pub names_out: *mut *mut LocalVector<Value>,
    pub values_out: *mut *mut LocalVector<Value>,
}

impl GetPrivateMembersClosure_4 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mode: VariableMode,
        name: DirectHandle<string::String>,
        value: DirectHandle<objects::Object>,
    ) {
        LocalVector::<Value>::push_back(*(*this).names_out, Local::<Value>::from_local(Utils::to_local_string(name)));
        LocalVector::<Value>::push_back(*(*this).values_out, Utils::to_local_object(value));
    }
}

rt::forward!(GetPrivateMembersClosure as CallWithSeed<IsStaticFlag, bool, 0, 0>: call(this: *const Self, flag: IsStaticFlag) -> bool = Self::call);
rt::forward!(GetPrivateMembersClosure_2 as CallWithSeed<IsStaticFlag, bool, 0, 0>: call(this: *const Self, flag: IsStaticFlag) -> bool = Self::call);
rt::forward!(GetPrivateMembersClosure_3 as CallWithMode: call(this: *const Self, mode: VariableMode, p2: DirectHandle<string::String>, p3: DirectHandle<objects::Object>) = Self::call);
rt::forward!(GetPrivateMembersClosure_4 as CallWithMode: call(this: *const Self, mode: VariableMode, name: DirectHandle<string::String>, value: DirectHandle<objects::Object>) = Self::call);

/// Forwards to v8::Object::CreationContext, but with special handling for
/// JSGlobalProxy objects.
pub unsafe fn get_creation_context(value: Local<Object>) -> MaybeLocal<Context> {
    if is_js_global_proxy_heap_object(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const value)).deref().base,
    ) {
        return MaybeLocal::new();
    }
    Object::get_creation_context(Local::<Object>::arrow(&raw const value))
}

/// Defines if VM will pause on exceptions or not.
/// If BreakOnAnyExceptions is set then VM will pause on caught and uncaught
/// exception, if BreakOnUncaughtException is set then VM will pause only on
/// uncaught exception, otherwise VM won't stop on any exception.
pub unsafe fn change_break_on_exception(isolate: *mut v8_isolate::Isolate, type_: ExceptionBreakState) {
    let i_isolate = isolate as *mut Isolate;
    Debug::change_break_on_exception(
        Isolate::debug(i_isolate),
        ExceptionBreakType::BreakCaughtException,
        matches!(type_, ExceptionBreakState::BreakOnCaughtException | ExceptionBreakState::BreakOnAnyException),
    );
    Debug::change_break_on_exception(
        Isolate::debug(i_isolate),
        ExceptionBreakType::BreakUncaughtException,
        matches!(type_, ExceptionBreakState::BreakOnUncaughtException | ExceptionBreakState::BreakOnAnyException),
    );
}

pub unsafe fn set_break_points_active(v8_isolate: *mut v8_isolate::Isolate, is_active: bool) {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    Debug::set_break_points_active(Isolate::debug(isolate), is_active);
}

pub unsafe fn prepare_step(v8_isolate: *mut v8_isolate::Isolate, action: StepAction, enter_functions: bool) {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8BasicScope::new(isolate));
    check!(Debug::check_execution_state(Isolate::debug(isolate)), c"isolate->debug()->CheckExecutionState()");
    // Clear all current stepping setup.
    Debug::clear_stepping(Isolate::debug(isolate));
    // Prepare step.
    Debug::set_step_over_enters_functions(
        Isolate::debug(isolate),
        matches!(action, StepAction::StepOver) && enter_functions,
    );
    Debug::prepare_step(Isolate::debug(isolate), debug::StepAction::from_raw(action as i8));
}

pub unsafe fn prepare_restart_frame(v8_isolate: *mut v8_isolate::Isolate, call_frame_ordinal: i32) -> bool {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8BasicScope::new(isolate));
    check!(Debug::check_execution_state(Isolate::debug(isolate)), c"isolate->debug()->CheckExecutionState()");
    rt::object!(it = DebugStackTraceIterator::construct(isolate, call_frame_ordinal));
    if DebugStackTraceIterator::done(it) || !DebugStackTraceIterator::can_be_restarted(it) {
        return false;
    }
    // Clear all current stepping setup.
    Debug::clear_stepping(Isolate::debug(isolate));
    Debug::set_step_over_enters_functions(Isolate::debug(isolate), false);
    DebugStackTraceIterator::prepare_restart(it);
    true
}

pub unsafe fn clear_stepping(v8_isolate: *mut v8_isolate::Isolate) {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    // Clear all current stepping setup.
    Debug::clear_stepping(Isolate::debug(isolate));
    Debug::set_step_over_enters_functions(Isolate::debug(isolate), false);
}

pub unsafe fn break_right_now(v8_isolate: *mut v8_isolate::Isolate, break_reasons: BreakReasons) -> bool {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8BasicScope::new(isolate));
    let delivered =
        Debug::handle_debug_break(Isolate::debug(isolate), IgnoreBreakMode::IgnoreIfAllFramesBlackboxed, break_reasons);
    if Debug::is_restart_frame_scheduled(Isolate::debug(isolate)) {
        Isolate::terminate_execution(isolate);
    }
    delivered
}

pub unsafe fn set_terminate_on_resume(v8_isolate: *mut v8_isolate::Isolate) {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    Debug::set_terminate_on_resume(Isolate::debug(isolate));
}

pub unsafe fn can_break_program(v8_isolate: *mut v8_isolate::Isolate) -> bool {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8BasicScope::new(isolate));
    !Debug::all_frames_on_stack_are_blackboxed(Isolate::debug(isolate))
}

impl ScriptSource {
    /// The number of characters in case of JavaScript or
    /// the size of the memory in case of WebAssembly.
    pub unsafe fn length(this: *const Self) -> usize {
        let source = Utils::open_direct_handle_script_source(this);
        if is_string_heap_object(source.deref_heap_object()) {
            return string::String::length(
                cast::<DirectHandle<HeapObject>, DirectHandle<string::String>, string::String, HeapObject>(source)
                    .arrow()
                    .arrow()
                    .arrow(),
            ) as usize;
        }
        Self::size(this)
    }

    /// The actual size of the source in bytes.
    pub unsafe fn size(this: *const Self) -> usize {
        let source = Utils::open_direct_handle_script_source(this);
        if is::<
            TaggedHeapObject,
            CastTraitsImpl<CppGCManaged<NativeModule>>,
            HeapObject,
            CastTraitsCppGCManagedBase,
            (),
            false,
            (),
            CastTraitsCppGCManagedBase,
            (),
            false,
            (),
            (),
            (),
            (),
        >(source.deref_heap_object())
        {
            return NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(
                &mut rt::scoped(
                    CppGCManaged::<NativeModule>::ptr::<{ TypeIdForManaged::<NativeModule>::VALUE as u32 }>(
                        cast::<
                            TaggedHeapObject,
                            Tagged<CppGCManaged<NativeModule>>,
                            CppGCManaged<NativeModule>,
                            HeapObject,
                        >(source.deref_heap_object())
                        .arrow(),
                    ),
                )
                .0,
            ))
            .size();
        }
        if !is_string_heap_object(source.deref_heap_object()) {
            return 0;
        }
        let string = cast::<DirectHandle<HeapObject>, DirectHandle<string::String>, string::String, HeapObject>(source);
        string::String::length(string.arrow().arrow().arrow()).wrapping_mul(
            if string::String::is_two_byte_representation(string.arrow().arrow().arrow()) { 2i32 } else { 1i32 } as u32,
        ) as usize
    }

    pub unsafe fn java_script_code(this: *const Self) -> MaybeLocal<String> {
        let source = Utils::open_direct_handle_script_source(this);
        if !is_string_heap_object(source.deref_heap_object()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_string(cast::<
            DirectHandle<HeapObject>,
            DirectHandle<string::String>,
            string::String,
            HeapObject,
        >(source)))
    }

    /// When the size is exceeded, returns `just` of an empty vector.
    pub unsafe fn get_wasm_bytecode(ret: *mut Maybe<vector<u8, allocator<u8>>>, this: *const Self, max_size: usize) {
        let source = Utils::open_direct_handle_script_source(this);
        if !is::<
            TaggedHeapObject,
            CastTraitsImpl<CppGCManaged<NativeModule>>,
            HeapObject,
            CastTraitsCppGCManagedBase,
            (),
            false,
            (),
            CastTraitsCppGCManagedBase,
            (),
            false,
            (),
            (),
            (),
            (),
        >(source.deref_heap_object())
        {
            *ret = Maybe::<vector<u8, allocator<u8>>>::new_2();
            return;
        }
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            ptr = CppGCManaged::<NativeModule>::ptr::<{ TypeIdForManaged::<NativeModule>::VALUE as u32 }>(
                cast::<TaggedHeapObject, Tagged<CppGCManaged<NativeModule>>, CppGCManaged<NativeModule>, HeapObject>(
                    source.deref_heap_object()
                )
                .arrow()
            )
        );
        let wire_bytes = NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut ptr));
        if wire_bytes.size() > max_size {
            just_5::<vector<u8, allocator<u8>>>(ret, &mut rt::scoped(vector::<u8, allocator<u8>>::new()).0);
            return;
        }
        just_5::<vector<u8, allocator<u8>>>(
            ret,
            &mut rt::scoped(vector::<u8, allocator<u8>>::with_first_first_2::<*const u8>(
                wire_bytes.begin(),
                wire_bytes.end(),
            ))
            .0,
        );
    }
}

impl Script {
    pub unsafe fn origin_options(this: *const Self) -> ScriptOriginOptions {
        script::Script::origin_options(Utils::open_direct_handle_script_2(this).arrow().arrow().arrow())
    }

    pub unsafe fn was_compiled(this: *const Self) -> bool {
        matches!(
            script::Script::compilation_state(Utils::open_direct_handle_script_2(this).arrow().arrow().arrow()),
            ScriptCompilationState::Compiled
        )
    }

    /// Whether the script was baked into the startup snapshot by the
    /// StartupSerializer. Intentionally preserved through the code cache.
    pub unsafe fn is_embedded(this: *const Self) -> bool {
        script::Script::is_embedded(Utils::open_direct_handle_script_2(this).arrow().arrow().arrow())
    }

    pub unsafe fn id(this: *const Self) -> i32 {
        script::Script::id(Utils::open_direct_handle_script_2(this).arrow().arrow().arrow())
    }

    pub unsafe fn start_line(this: *const Self) -> i32 {
        script::Script::line_offset(Utils::open_direct_handle_script_2(this).arrow().arrow().arrow())
    }

    pub unsafe fn start_column(this: *const Self) -> i32 {
        script::Script::column_offset(Utils::open_direct_handle_script_2(this).arrow().arrow().arrow())
    }

    pub unsafe fn end_line(this: *const Self) -> i32 {
        let script = Utils::open_direct_handle_script_2(this);
        if matches!(script::Script::type_(script.arrow().arrow().arrow()), ScriptType::Wasm) {
            return 0;
        }
        if !is_string_heap_object(script::Script::source(script.arrow().arrow().arrow()).base) {
            return script::Script::line_offset(script.arrow().arrow().arrow());
        }
        let isolate = Isolate::Current();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut info = ScriptPositionInfo::new();
        script::Script::get_position_info_script(
            script,
            string::String::length(
                cast::<
                    TaggedUnion<Union<string::String, Undefined>>,
                    Tagged<string::String>,
                    string::String,
                    Union<string::String, Undefined>,
                >(script::Script::source(script.arrow().arrow().arrow()))
                .arrow(),
            ) as i32,
            &raw mut info,
            OffsetFlag::WithOffset,
        );
        info.line
    }

    pub unsafe fn end_column(this: *const Self) -> i32 {
        let script = Utils::open_direct_handle_script_2(this);
        if matches!(script::Script::type_(script.arrow().arrow().arrow()), ScriptType::Wasm) {
            return NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(
                &mut rt::scoped(script::Script::wasm_native_module(script.arrow().arrow().arrow())).0,
            ))
            .length();
        }
        if !is_string_heap_object(script::Script::source(script.arrow().arrow().arrow()).base) {
            return script::Script::column_offset(script.arrow().arrow().arrow());
        }
        let isolate = Isolate::Current();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut info = ScriptPositionInfo::new();
        script::Script::get_position_info_script(
            script,
            string::String::length(
                cast::<
                    TaggedUnion<Union<string::String, Undefined>>,
                    Tagged<string::String>,
                    string::String,
                    Union<string::String, Undefined>,
                >(script::Script::source(script.arrow().arrow().arrow()))
                .arrow(),
            ) as i32,
            &raw mut info,
            OffsetFlag::WithOffset,
        );
        info.column
    }

    pub unsafe fn name(this: *const Self) -> MaybeLocal<String> {
        let script = Utils::open_direct_handle_script_2(this);
        let isolate = Isolate::Current();
        let value = DirectHandle::<objects::Object>::with_object_object(
            script::Script::name(script.arrow().arrow().arrow()),
            isolate,
        );
        if !is_string(value.deref_object()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_string(cast::<
            DirectHandle<objects::Object>,
            DirectHandle<string::String>,
            string::String,
            objects::Object,
        >(value)))
    }

    pub unsafe fn source_url(this: *const Self) -> MaybeLocal<String> {
        let script = Utils::open_direct_handle_script_2(this);
        let isolate = Isolate::Current();
        let value = DirectHandle::<PrimitiveHeapObject>::with_object(
            <Tagged<PrimitiveHeapObject>>::from_tagged_union::<Union<string::String, Undefined>>(
                script::Script::source_url(script.arrow().arrow().arrow()),
            ),
            isolate,
        );
        if !is_string_heap_object(value.deref().base) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_string(cast::<
            DirectHandle<PrimitiveHeapObject>,
            DirectHandle<string::String>,
            string::String,
            PrimitiveHeapObject,
        >(value)))
    }

    pub unsafe fn source_mapping_url(this: *const Self) -> MaybeLocal<String> {
        let script = Utils::open_direct_handle_script_2(this);
        let isolate = Isolate::Current();
        let value = DirectHandle::<objects::Object>::with_object_object(
            script::Script::source_mapping_url(script.arrow().arrow().arrow()),
            isolate,
        );
        if !is_string(value.deref_object()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_string(cast::<
            DirectHandle<objects::Object>,
            DirectHandle<string::String>,
            string::String,
            objects::Object,
        >(value)))
    }

    pub unsafe fn debug_id(this: *const Self) -> MaybeLocal<String> {
        let script = Utils::open_direct_handle_script_2(this);
        let isolate = Isolate::Current();
        let value = DirectHandle::<objects::Object>::with_object_object(
            TaggedObject::from_tagged_impl(script::Script::debug_id(script.arrow().arrow().arrow()).base.base),
            isolate,
        );
        if !is_string(value.deref_object()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_string(cast::<
            DirectHandle<objects::Object>,
            DirectHandle<string::String>,
            string::String,
            objects::Object,
        >(value)))
    }

    pub unsafe fn get_sha256_hash(this: *const Self) -> MaybeLocal<String> {
        let script = Utils::open_direct_handle_script_2(this);
        let isolate = Isolate::Current();
        let value = script::Script::get_script_hash(isolate, script, /* forceForInspector: */ true);
        MaybeLocal::from_local(Utils::to_local_string(value))
    }

    pub unsafe fn source(this: *const Self) -> Local<ScriptSource> {
        let script = Utils::open_direct_handle_script_2(this);
        let isolate = Isolate::Current();
        if matches!(script::Script::type_(script.arrow().arrow().arrow()), ScriptType::Wasm) {
            let wasm_native_module = DirectHandle::<objects::Object>::with_object_object(
                script::Script::wasm_managed_native_module(script.arrow().arrow().arrow()),
                isolate,
            );
            return Utils::convert::<objects::Object, ScriptSource>(wasm_native_module);
        }
        let source = DirectHandle::<PrimitiveHeapObject>::with_object(
            <Tagged<PrimitiveHeapObject>>::from_tagged_union::<Union<string::String, Undefined>>(
                script::Script::source(script.arrow().arrow().arrow()),
            ),
            isolate,
        );
        Utils::convert::<PrimitiveHeapObject, ScriptSource>(source)
    }

    pub unsafe fn is_wasm(this: *const Self) -> bool {
        matches!(
            script::Script::type_(Utils::open_direct_handle_script_2(this).arrow().arrow().arrow()),
            ScriptType::Wasm
        )
    }

    pub unsafe fn is_module(this: *const Self) -> bool {
        script::Script::origin_options(Utils::open_direct_handle_script_2(this).arrow().arrow().arrow()).is_module()
    }
}

pub unsafe fn get_smi_value(array: DirectHandle<FixedArray>, index: i32) -> i32 {
    Smi::to_int(<TaggedArrayBase<FixedArray, objects::Object>>::get(
        array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, objects::Object>,
        index as u32,
    ))
}

pub unsafe fn compare_break_location(loc1: *const BreakLocation, loc2: *const BreakLocation) -> bool {
    BreakLocation::position(loc1) < BreakLocation::position(loc2)
}

impl Script {
    pub unsafe fn get_possible_breakpoints(
        this: *const Self,
        start: *const Location,
        end: *const Location,
        restrict_to_function: bool,
        locations: *mut vector<interface_types::BreakLocation, allocator<interface_types::BreakLocation>>,
    ) -> bool {
        check!(!Location::is_empty(start), c"!start.IsEmpty()");
        let script = Utils::open_handle_script_2(this);
        if matches!(script::Script::type_(script.arrow().arrow()), ScriptType::Wasm) {
            rt::scoped!(
                CppGCManagedPtr<NativeModule>,
                native_module = script::Script::wasm_native_module(script.arrow().arrow())
            );
            return wasm_objects::WasmScript::get_possible_breakpoints(
                CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
                start,
                end,
                locations,
            );
        }
        let isolate = Isolate::Current();
        let mut start_offset: i32 = 0;
        let mut end_offset: i32 = 0;
        if !Maybe::<i32>::to(&Self::get_source_offset(this, start, GetSourceOffsetMode::Clamp), &raw mut start_offset) {
            return false;
        }
        if Location::is_empty(end) {
            end_offset = i32::MAX;
        } else if !Maybe::<i32>::to(
            &Self::get_source_offset(this, end, GetSourceOffsetMode::Clamp),
            &raw mut end_offset,
        ) {
            return false;
        }
        if start_offset >= end_offset {
            return true;
        }
        rt::scoped!(vector<BreakLocation, allocator<BreakLocation>>, v8_locations = vector::<BreakLocation, allocator<BreakLocation>>::new());
        if !Debug::get_possible_breakpoints(
            Isolate::debug(isolate),
            script,
            start_offset,
            end_offset,
            restrict_to_function,
            &raw mut v8_locations,
        ) {
            return false;
        }
        sort_with_comp::<
            __wrap_iter<*mut BreakLocation>,
            Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>,
            *mut BreakLocation,
            (),
            __unwrap_iter_impl<__wrap_iter<*mut BreakLocation>>,
        >(
            vector::<BreakLocation, allocator<BreakLocation>>::begin_mut(&raw mut v8_locations),
            vector::<BreakLocation, allocator<BreakLocation>>::end_mut(&raw mut v8_locations),
            Some(compare_break_location),
        );
        for v8_location in rt::each(
            vector::<BreakLocation, allocator<BreakLocation>>::begin_mut(&raw mut v8_locations).__i,
            vector::<BreakLocation, allocator<BreakLocation>>::end_mut(&raw mut v8_locations).__i,
        ) {
            let location = Self::get_source_location(this, BreakLocation::position(v8_location));
            vector::<interface_types::BreakLocation, allocator<interface_types::BreakLocation>>::emplace_back_6::<
                i32,
                i32,
                BreakLocationType,
                i32,
                i32,
                BreakLocationType,
            >(
                locations,
                Location::get_line_number(&raw const location),
                Location::get_column_number(&raw const location),
                BreakLocation::type_(v8_location),
            );
        }
        true
    }

    pub unsafe fn get_source_offset(
        this: *const Self,
        location: *const Location,
        mode: GetSourceOffsetMode,
    ) -> Maybe<i32> {
        let script = Utils::open_direct_handle_script_2(this);
        if matches!(script::Script::type_(script.arrow().arrow().arrow()), ScriptType::Wasm) {
            return if Location::get_line_number(location) == 0 {
                just::<i32>(Location::get_column_number(location))
            } else {
                nothing_i32()
            };
        }
        let mut line = Location::get_line_number(location);
        let mut column = Location::get_column_number(location);
        if !script::Script::has_source_url_comment(script.arrow().arrow().arrow()) {
            // Line/column number for inline <script>s with sourceURL annotation
            // are supposed to be related to the <script> tag, otherwise they
            // are relative to the parent file. Keep this in sync with the logic
            // in get_source_location() below.
            line = line.wrapping_sub(script::Script::line_offset(script.arrow().arrow().arrow()));
            if line == 0 {
                column = column.wrapping_sub(script::Script::column_offset(script.arrow().arrow().arrow()));
            }
        }
        let isolate = Isolate::Current();
        script::Script::init_line_ends(isolate, script);
        let line_ends =
            cast::<DirectHandle<Union<Smi, FixedArray>>, DirectHandle<FixedArray>, FixedArray, Union<Smi, FixedArray>>(
                direct_handle_tagged::<TaggedUnion<Union<Smi, FixedArray>, TaggedObject>, Union<Smi, FixedArray>>(
                    script::Script::line_ends(script.arrow().arrow().arrow()),
                    isolate,
                ),
            );
        if line < 0 {
            if matches!(mode, GetSourceOffsetMode::Clamp) {
                return just::<i32>(0);
            }
            return Maybe::<i32>::new();
        }
        let lines_end_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            line_ends.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        if line as u32 >= lines_end_len {
            if matches!(mode, GetSourceOffsetMode::Clamp) {
                return just::<i32>(get_smi_value(line_ends, lines_end_len.wrapping_sub(1) as i32));
            }
            return Maybe::<i32>::new();
        }
        if column < 0 {
            if !matches!(mode, GetSourceOffsetMode::Clamp) {
                return Maybe::<i32>::new();
            }
            column = 0;
        }
        let mut offset = column;
        if line > 0 {
            let prev_line_end_offset = get_smi_value(line_ends, line - 1);
            offset = offset.wrapping_add(prev_line_end_offset.wrapping_add(1));
        }
        let line_end_offset = get_smi_value(line_ends, line);
        if offset > line_end_offset {
            // Be permissive with columns that don't exist,
            // as long as they are clearly within the range
            // of the script.
            if (line as u32) < lines_end_len - 1 || matches!(mode, GetSourceOffsetMode::Clamp) {
                return just_copy::<i32>(line_end_offset);
            }
            return Maybe::<i32>::new();
        }
        just_copy::<i32>(offset)
    }

    pub unsafe fn get_source_location(this: *const Self, offset: i32) -> Location {
        let script = Utils::open_direct_handle_script_2(this);
        let mut info = ScriptPositionInfo::new();
        script::Script::get_position_info_script(script, offset, &raw mut info, OffsetFlag::WithOffset);
        if script::Script::has_source_url_comment(script.arrow().arrow().arrow()) {
            // Line/column number for inline <script>s with sourceURL annotation
            // are supposed to be related to the <script> tag, otherwise they
            // are relative to the parent file. Keep this in sync with the logic
            // in get_source_offset() above.
            info.line = info.line.wrapping_sub(script::Script::line_offset(script.arrow().arrow().arrow()));
            if info.line == 0 {
                info.column = info.column.wrapping_sub(script::Script::column_offset(script.arrow().arrow().arrow()));
            }
        }
        {
            rt::local!(v = Location::construct_with_line_number(info.line, info.column));
            *v
        }
    }

    pub unsafe fn set_breakpoint(
        this: *const Self,
        condition: Local<String>,
        location: *mut Location,
        id: *mut i32,
    ) -> bool {
        let script = Utils::open_handle_script_2(this);
        let isolate = Isolate::Current();
        let mut offset: i32 = 0;
        if !Maybe::<i32>::to(&Self::get_source_offset(this, location, GetSourceOffsetMode::Strict), &raw mut offset) {
            return false;
        }
        if !Debug::set_break_point_for_script(
            Isolate::debug(isolate),
            script,
            Utils::open_direct_handle_string(Local::<String>::deref(&raw const condition)),
            &raw mut offset,
            id,
        ) {
            return false;
        }
        Location::assign_move(location, &mut Self::get_source_location(this, offset));
        true
    }

    pub unsafe fn set_instrumentation_breakpoint(this: *const Self, id: *mut i32) -> bool {
        let script = Utils::open_direct_handle_script_2(this);
        let isolate = Isolate::Current();
        if matches!(script::Script::type_(script.arrow().arrow().arrow()), ScriptType::Wasm) {
            Debug::set_instrumentation_breakpoint_for_wasm_script(Isolate::debug(isolate), script, id);
            return true;
        }
        rt::local!(it = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script.deref()));
        let mut sfi = SharedFunctionInfoScriptIterator::next(it);
        while !sfi.base.is_null() {
            // Node.js compiles CJS modules via ScriptCompiler::compile_function so that
            // module-local bindings like __filename can be injected as function
            // parameters without leaking into the global scope. The resulting Script
            // carries two SFIs: a synthetic toplevel that just returns the wrapped
            // function, and the wrapped SFI that the embedder actually invokes. For
            // such scripts we should pick the wrapped SFI.
            if if script::Script::is_wrapped(script.arrow().arrow().arrow()) {
                SharedFunctionInfo::is_wrapped(sfi.arrow())
            } else {
                SharedFunctionInfo::is_toplevel(sfi.arrow())
            } {
                return Debug::set_breakpoint_for_function(
                    Isolate::debug(isolate),
                    handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(sfi, isolate),
                    DirectHandle::<string::String>::from_handle_internalized_string(
                        FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                    ),
                    id,
                    BreakPointKind::Instrumentation,
                );
            }
            sfi = SharedFunctionInfoScriptIterator::next(it);
        }
        false
    }

    pub unsafe fn remove_wasm_breakpoint(this: *mut Self, id: i32) {
        let script = Utils::open_direct_handle_script_2(this);
        let isolate = Isolate::Current();
        Debug::remove_breakpoint_for_wasm_script(Isolate::debug(isolate), script, id);
    }
}

pub unsafe fn remove_breakpoint(v8_isolate: *mut v8_isolate::Isolate, id: i32) {
    let isolate = v8_isolate as *mut Isolate;
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    Debug::remove_breakpoint(Isolate::debug(isolate), id);
}

pub unsafe fn get_current_platform() -> *mut Platform { V8::get_current_platform() }

pub unsafe fn force_garbage_collection(isolate: *mut v8_isolate::Isolate, embedder_stack_state: EmbedderStackState) {
    rt::object!(
        stack_scope = EmbedderStackStateScope::construct(
            Isolate::heap_mut(isolate as *mut Isolate),
            EmbedderStackStateOrigin::ImplicitThroughTask,
            embedder_stack_state
        )
    );
    v8_isolate::Isolate::low_memory_notification(isolate);
}

impl WasmScript {
    pub unsafe fn cast(script: *mut Script) -> *mut Self {
        check!(Script::is_wasm(script), c"script->IsWasm()");
        script as *mut Self
    }
}

pub unsafe fn get_debug_symbol_type(type_: WasmDebugSymbolsType) -> Maybe<DebugSymbolsType> {
    match type_ {
        WasmDebugSymbolsType::EmbeddedDWARF => just::<DebugSymbolsType>(DebugSymbolsType::EmbeddedDWARF),
        WasmDebugSymbolsType::ExternalDWARF => just::<DebugSymbolsType>(DebugSymbolsType::ExternalDWARF),
        WasmDebugSymbolsType::SourceMap => just::<DebugSymbolsType>(DebugSymbolsType::SourceMap),
        WasmDebugSymbolsType::None_ => Maybe::<DebugSymbolsType>::new(),
    }
}

impl WasmScript {
    pub unsafe fn get_debug_symbols(
        ret: *mut vector<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>>,
        this: *const Self,
    ) {
        let script = Utils::open_direct_handle_script_2(this as *const Script);
        *ret = vector::<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>>::new();
        let _debug_symbols = rt::guard(ret);
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = script::Script::wasm_native_module(script.arrow().arrow().arrow())
        );
        let mut symbols =
            (*NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module))).debug_symbols;
        let mut i: usize = 0;
        while i < array::<WasmDebugSymbols, 3>::size_2(&raw const symbols) {
            'next: {
                let symbol = array::<WasmDebugSymbols, 3>::index_mut(&raw mut symbols, i) as *const WasmDebugSymbols;
                let type_ = get_debug_symbol_type((*symbol).type_);
                if type_.is_nothing() {
                    break 'next;
                }
                let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(
                    CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module),
                ));
                let external_url = ModuleWireBytes::get_name_or_null(&raw const wire_bytes, (*symbol).external_url);
                vector::<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>>::push_back_move_4(
                    ret,
                    &mut WasmScriptDebugSymbols {
                        type_: Maybe::<DebugSymbolsType>::from_just(&raw const type_),
                        external_url: span::<i8, *const i8>::from_r_2(external_url),
                    },
                );
            }
            i += 1;
        }
        core::mem::forget(_debug_symbols);
    }

    pub unsafe fn num_functions(this: *const Self) -> i32 {
        let script = Utils::open_direct_handle_script_2(this as *const Script);
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = script::Script::wasm_native_module(script.arrow().arrow().arrow())
        );
        let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        vector::<WasmFunction, allocator<WasmFunction>>::size(&raw const (*module).functions) as i32
    }

    pub unsafe fn num_imported_functions(this: *const Self) -> i32 {
        let script = Utils::open_direct_handle_script_2(this as *const Script);
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = script::Script::wasm_native_module(script.arrow().arrow().arrow())
        );
        let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        (*module).num_imported_functions as i32
    }

    pub unsafe fn get_function_range(this: *const Self, function_index: i32) -> pair<i32, i32> {
        let script = Utils::open_direct_handle_script_2(this as *const Script);
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = script::Script::wasm_native_module(script.arrow().arrow().arrow())
        );
        let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        let func = vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*module).functions,
            function_index as usize,
        );
        make_pair::<i32, i32>((*func).code.offset() as i32, (*func).code.end_offset() as i32)
    }

    pub unsafe fn get_containing_function(this: *const Self, byte_offset: i32) -> i32 {
        let script = Utils::open_direct_handle_script_2(this as *const Script);
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = script::Script::wasm_native_module(script.arrow().arrow().arrow())
        );
        let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        get_containing_wasm_function(module, byte_offset as u32)
    }

    pub unsafe fn disassemble(
        this: *mut Self,
        collector: *mut DisassemblyCollector,
        function_body_offsets: *mut vector<i32, allocator<i32>>,
    ) {
        let script = Utils::open_direct_handle_script_2(this as *const Script);
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = script::Script::wasm_native_module(script.arrow().arrow().arrow())
        );
        let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(
            &raw mut native_module,
        )));
        disassemble_wasm_module(
            module,
            wire_bytes,
            NativeModule::get_names_provider(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module)),
            collector,
            function_body_offsets,
        );
    }
}

/// "Static" version of WasmScript::disassemble, for use with cached scripts
/// where we only have raw wire bytes available.
pub unsafe fn disassemble(
    wire_bytes: ConstVector<u8>,
    collector: *mut DisassemblyCollector,
    function_body_offsets: *mut vector<i32, allocator<i32>>,
) {
    wasm_disassembler::disassemble(wire_bytes, collector, function_body_offsets);
}

impl WasmScript {
    pub unsafe fn get_function_hash(this: *mut Self, function_index: i32) -> u32 {
        let script = Utils::open_direct_handle_script_2(this as *const Script);
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = script::Script::wasm_native_module(script.arrow().arrow().arrow())
        );
        let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        let func = vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*module).functions,
            function_index as usize,
        );
        let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(
            &raw mut native_module,
        )));
        let function_bytes = wire_bytes.get_function_bytes(func);
        // TODO(herhut): Maybe also take module, name and signature into account.
        StringHasher::hash_sequential_string::<u8>(
            function_bytes.begin(),
            function_bytes.length() as u32,
            HashSeed::default(),
            std::ptr::null_mut::<optional<bool>>(),
        )
    }

    pub unsafe fn get_module_build_id(this: *const Self) -> Maybe<span<u8, *const u8>> {
        let script = Utils::open_direct_handle_script_2(this as *const Script);
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = script::Script::wasm_native_module(script.arrow().arrow().arrow())
        );
        let wasm_module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        let build_id = &raw const (*wasm_module).build_id;
        if (*build_id).is_empty() {
            return Maybe::<span<u8, *const u8>>::new_2();
        }
        just::<span<u8, *const u8>>(span::<u8, *const u8>::with_first(
            NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module))
                .begin()
                .offset((*build_id).offset() as isize),
            (*build_id).length() as usize,
        ))
    }

    pub unsafe fn code_offset(this: *const Self) -> i32 {
        let script = Utils::open_direct_handle_script_2(this as *const Script);
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module = script::Script::wasm_native_module(script.arrow().arrow().arrow())
        );
        let module = NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
        // If the module contains at least one function, the code offset must have
        // been initialized, and it cannot be zero.
        (*module).code.offset() as i32
    }
}

impl Location {
    pub unsafe fn construct_with_line_number(this: *mut Self, line_number: i32, column_number: i32) {
        (*this).line_number = line_number;
        (*this).column_number = column_number;
        (*this).is_empty = false;
    }

    /// Create empty location.
    pub unsafe fn construct(this: *mut Self) {
        (*this).line_number = *LINE_OFFSET_NOT_FOUND.p();
        (*this).column_number = *LINE_OFFSET_NOT_FOUND.p();
        (*this).is_empty = true;
    }

    pub unsafe fn get_line_number(this: *const Self) -> i32 { (*this).line_number }

    pub unsafe fn get_column_number(this: *const Self) -> i32 { (*this).column_number }

    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).is_empty }
}

pub unsafe fn get_loaded_scripts(mut v8_isolate: *mut v8_isolate::Isolate, scripts: *mut VectorScriptGlobal) {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    {
        rt::local!(iterator = ScriptIterator::construct(isolate));
        let mut script = ScriptIterator::next(iterator);
        while !script.base.is_null() {
            'next: {
                if !matches!(script::Script::type_(script.arrow()), ScriptType::Normal)
                    && !matches!(script::Script::type_(script.arrow()), ScriptType::Wasm)
                {
                    break 'next;
                }
                if !script::Script::has_valid_source(script.arrow()) {
                    break 'next;
                }
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                let script_handle = DirectHandle::<script::Script>::with_object(script, isolate);
                VectorScriptGlobal::emplace_back_7::<
                    *mut v8_isolate::Isolate,
                    Local<Script>,
                    *mut v8_isolate::Isolate,
                    Local<Script>,
                >(
                    scripts,
                    &raw mut v8_isolate,
                    &mut to_api_handle::<Script>(DirectHandle::<objects::Object>::from_direct_handle_script(
                        script_handle,
                    )),
                );
            }
            script = ScriptIterator::next(iterator);
        }
    }
}

pub unsafe fn get_context_scripts(v8_isolate: *mut v8_isolate::Isolate, context_scripts: *mut MapI32UnorderedSet) {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    Debug::get_context_scripts(Isolate::debug(isolate), context_scripts);
}

pub unsafe fn get_script_origin(v8_isolate: *mut v8_isolate::Isolate, script_id: i32) -> OptionalScriptOrigin {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    {
        rt::local!(iterator = ScriptIterator::construct(isolate));
        let mut script = ScriptIterator::next(iterator);
        while !script.base.is_null() {
            if script::Script::id(script.arrow()) == script_id {
                let script_name = DirectHandle::<objects::Object>::with_object_object(
                    script::Script::get_name_or_source_url(script.arrow()),
                    isolate,
                );
                let source_map_url = DirectHandle::<objects::Object>::with_object_object(
                    script::Script::source_mapping_url(script.arrow()),
                    isolate,
                );
                let host_defined_options = DirectHandle::<objects::Object>::with_object_object(
                    TaggedObject::from_tagged_impl(script::Script::host_defined_options(script.arrow()).base.base),
                    isolate,
                );
                let options = script::Script::origin_options(script.arrow());
                let is_wasm = matches!(script::Script::type_(script.arrow()), ScriptType::Wasm);
                rt::local!(
                    origin = ScriptOrigin::construct(
                        Utils::to_local_object(script_name),
                        script::Script::line_offset(script.arrow()),
                        script::Script::column_offset(script.arrow()),
                        options.is_shared_cross_origin(),
                        script::Script::id(script.arrow()),
                        Utils::to_local_object(source_map_url),
                        options.is_opaque(),
                        is_wasm,
                        options.is_module(),
                        Local::<Data>::from_local_value(Utils::to_local_object(host_defined_options))
                    )
                );
                return OptionalScriptOrigin::from_v_3(origin);
            }
            script = ScriptIterator::next(iterator);
        }
    }
    OptionalScriptOrigin::from_nullopt_t(NULLOPT)
}

pub unsafe fn compile_inspector_script(
    v8_isolate: *mut v8_isolate::Isolate,
    source: Local<String>,
) -> MaybeLocal<UnboundScript> {
    let isolate = v8_isolate as *mut Isolate;
    let context = Utils::to_local::<NativeContext, Context>(Isolate::native_context(isolate));
    rt::object!(api_scope = PrepareForDebugInterfaceExecutionScope::construct(isolate, context));
    let str_ = Utils::open_handle_ptr(Local::<String>::deref(&raw const source));
    let mut result = DirectHandle::<SharedFunctionInfo>::new();
    let cached_data: *mut AlignedCachedData = std::ptr::null_mut::<AlignedCachedData>();
    let mut compilation_details = CompilationDetails::new();
    let maybe_function_info = Compiler::get_shared_function_info_for_script_with_cached_data(
        isolate,
        str_,
        &ScriptDetails::new(),
        cached_data,
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheBecauseInspector,
        if V8_FLAGS.expose_inspector_scripts.to_bool() {
            NativesFlag::NOT_NATIVES_CODE
        } else {
            NativesFlag::INSPECTOR_CODE
        },
        &raw mut compilation_details,
    );
    let has_exception = !maybe_function_info.to_handle(&raw mut result);
    if has_exception {
        return MaybeLocal::new();
    }
    MaybeLocal::from_local(PrepareForDebugInterfaceExecutionScope::escape(
        api_scope,
        to_api_handle::<UnboundScript>(DirectHandle::<objects::Object>::from_direct_handle_shared_function_info(
            result,
        )),
    ))
}

pub unsafe fn enter_debugging_for_isolate(v8_isolate: *mut v8_isolate::Isolate) {
    let isolate = v8_isolate as *mut Isolate;
    WasmEngine::enter_debugging_for_isolate(get_wasm_engine(), isolate);
}

pub unsafe fn leave_debugging_for_isolate(v8_isolate: *mut v8_isolate::Isolate) {
    let isolate = v8_isolate as *mut Isolate;
    WasmEngine::leave_debugging_for_isolate(get_wasm_engine(), isolate);
}

pub unsafe fn set_debug_delegate(v8_isolate: *mut v8_isolate::Isolate, delegate: *mut DebugDelegate) {
    let isolate = v8_isolate as *mut Isolate;
    if !delegate.is_null() {
        Utils::api_check(
            !Isolate::serializer_enabled(isolate),
            c"v8::debug::SetDebugDelegate".as_ptr(),
            c"Cannot set debug delegate while creating a snapshot".as_ptr(),
        );
    }
    Debug::set_debug_delegate(Isolate::debug(isolate), delegate);
}

pub unsafe fn set_async_event_delegate(v8_isolate: *mut v8_isolate::Isolate, delegate: *mut AsyncEventDelegate) {
    Isolate::set_async_event_delegate(v8_isolate as *mut Isolate, delegate);
}

pub unsafe fn reset_blackboxed_state_cache(v8_isolate: *mut v8_isolate::Isolate, script: Local<Script>) {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    rt::local!(
        iter = SharedFunctionInfoScriptIterator::construct_with_isolate(
            isolate,
            Utils::open_direct_handle_script_2(Local::<Script>::deref(&raw const script)).deref()
        )
    );
    let mut info = SharedFunctionInfoScriptIterator::next(iter);
    while !info.base.is_null() {
        let mut debug_info = Debug::try_get_debug_info(Isolate::debug(isolate), info);
        if debug_info.to_bool() {
            DebugInfo::set_computed_debug_is_blackboxed(
                (*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow(),
                false,
            );
        }
        info = SharedFunctionInfoScriptIterator::next(iter);
    }
}

pub unsafe fn estimated_value_size(v8_isolate: *mut v8_isolate::Isolate, value: Local<Value>) -> i32 {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    let object = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const value) as *const Data);
    if is_smi_object(object.deref_object()) {
        return TAGGED_SIZE;
    }
    check!(is_heap_object(object.deref_object()), c"IsHeapObject(*object)");
    HeapObject::size(
        cast::<DirectHandle<objects::Object>, DirectHandle<HeapObject>, HeapObject, objects::Object>(object)
            .arrow()
            .arrow_heap_object()
            .arrow(),
    )
}

impl AccessorPair {
    pub unsafe fn check_cast(that: *mut Value) {
        let obj = Utils::open_direct_handle_data(that as *const Data);
        Utils::api_check(
            is_accessor_pair(obj.deref_object()),
            c"v8::debug::AccessorPair::Cast".as_ptr(),
            c"Value is not a v8::debug::AccessorPair".as_ptr(),
        );
    }
}

impl WasmValueObject {
    pub unsafe fn check_cast(that: *mut Value) {
        let obj = Utils::open_direct_handle_data(that as *const Data);
        Utils::api_check(
            is_wasm_value_object(obj.deref_object()),
            c"v8::debug::WasmValueObject::Cast".as_ptr(),
            c"Value is not a v8::debug::WasmValueObject".as_ptr(),
        );
    }

    pub unsafe fn is_wasm_value_object(that: Local<Value>) -> bool {
        let obj = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const that) as *const Data);
        is_wasm_value_object(obj.deref_object())
    }

    pub unsafe fn type_(this: *const Self) -> Local<String> {
        let object = cast::<
            DirectHandle<JSReceiver>,
            DirectHandle<debug_wasm_objects::WasmValueObject>,
            debug_wasm_objects::WasmValueObject,
            JSReceiver,
        >(Utils::open_direct_handle_object(this as *const Object));
        let isolate = Isolate::Current();
        let type_ = DirectHandle::<string::String>::with_object(
            debug_wasm_objects::WasmValueObject::type_(object.arrow().arrow().arrow()),
            isolate,
        );
        Utils::to_local_string(type_)
    }
}

pub unsafe fn get_builtin(v8_isolate: *mut v8_isolate::Isolate, requested_builtin: Builtin) -> Local<Function> {
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    rt::scoped!(HandleScope, handle_scope = HandleScope::new(isolate));
    let _cmp = cmp_eq_impl_builtin(requested_builtin, Builtin::StringToLowerCase);
    rt::check!(_cmp, v8_fatal, c"requested_builtin == kStringToLowerCase");
    let builtin = builtin::StringPrototypeToLocaleLowerCase;
    let factory = Isolate::factory(isolate);
    let name = DirectHandle::<string::String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    let context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
    let info = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
        factory,
        MaybeDirectHandle::<string::String>::from_direct_handle(name),
        builtin,
        0,
        ADAPT,
        FunctionKind::NormalFunction,
    ));
    SharedFunctionInfo::set_language_mode(info.arrow().arrow().arrow(), LanguageMode::Strict);
    let fun: Handle<JSFunction> = {
        rt::local!(
            t = JSFunctionBuilder::construct(
                isolate,
                info,
                DirectHandle::<contexts::Context>::from_direct_handle_native_context(context)
            )
        );
        JSFunctionBuilder::build(JSFunctionBuilder::set_map(
            t,
            DirectHandle::<Map>::from_handle(Isolate::function_without_prototype_map(isolate)),
        ))
    };
    Utils::to_local::<JSFunction, Function>(HandleScope::close_and_escape::<JSFunction>(&raw mut handle_scope, fun))
}

pub unsafe fn set_console_delegate(v8_isolate: *mut v8_isolate::Isolate, delegate: *mut ConsoleDelegate) {
    let isolate = v8_isolate as *mut Isolate;
    if delegate.is_null() {
        Isolate::set_console_delegate(isolate, std::ptr::null_mut::<ConsoleDelegate>());
    } else {
        Isolate::set_console_delegate(isolate, delegate);
    }
}

impl ConsoleCallArguments {
    pub unsafe fn construct(this: *mut Self, info: *const FunctionCallbackInfo<Value>) {
        (*this).isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        (*this).values = FunctionCallbackInfo::<Value>::address_of_first_argument(info);
        (*this).length = FunctionCallbackInfo::<Value>::length(info);
    }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate, args: *const BuiltinArguments) {
        (*this).isolate = isolate as *mut v8_isolate::Isolate;
        (*this).values =
            if (*args).length() > 1 { (*args).address_of_first_argument() } else { std::ptr::null_mut::<usize>() };
        (*this).length = (*args).length().wrapping_sub(1);
    }
}

pub unsafe fn create_message_from_exception(
    v8_isolate: *mut v8_isolate::Isolate,
    v8_error: Local<Value>,
) -> Local<Message> {
    let obj = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const v8_error) as *const Data);
    let isolate = v8_isolate as *mut Isolate;
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
    Utils::message_to_local(HandleScope::close_and_escape::<JSMessageObject>(
        &raw mut scope,
        Isolate::create_message_from_exception(isolate, obj),
    ))
}

impl GeneratorObject {
    pub unsafe fn script(this: *mut Self) -> MaybeLocal<Script> {
        let obj = Utils::open_direct_handle_generator_object(this);
        let maybe_script = TaggedObject::from_tagged_impl(
            SharedFunctionInfo::script(
                JSFunction::shared(JSGeneratorObject::function(obj.arrow().arrow().arrow()).arrow()).arrow(),
            )
            .base,
        );
        if !is_script(maybe_script) {
            return MaybeLocal::new();
        }
        let isolate = Isolate::Current();
        let script = DirectHandle::<script::Script>::with_object(
            cast::<TaggedObject, Tagged<script::Script>, script::Script, objects::Object>(maybe_script),
            isolate,
        );
        MaybeLocal::from_local(to_api_handle::<Script>(DirectHandle::<objects::Object>::from_direct_handle_script(
            script,
        )))
    }

    pub unsafe fn function(this: *mut Self) -> Local<Function> {
        let obj = Utils::open_direct_handle_generator_object(this);
        Utils::to_local_js_function(direct_handle_tagged::<Tagged<JSFunction>, JSFunction>(
            JSGeneratorObject::function(obj.arrow().arrow().arrow()),
            Isolate::Current(),
        ))
    }

    pub unsafe fn suspended_location(this: *mut Self) -> Location {
        let obj = Utils::open_direct_handle_generator_object(this);
        check!(JSGeneratorObject::is_suspended(obj.arrow().arrow().arrow()), c"obj->is_suspended()");
        let maybe_script = TaggedObject::from_tagged_impl(
            SharedFunctionInfo::script(
                JSFunction::shared(JSGeneratorObject::function(obj.arrow().arrow().arrow()).arrow()).arrow(),
            )
            .base,
        );
        if !is_script(maybe_script) {
            return {
                rt::local!(v = Location::construct());
                *v
            };
        }
        let isolate = Isolate::Current();
        let script = DirectHandle::<script::Script>::with_object(
            cast::<TaggedObject, Tagged<script::Script>, script::Script, objects::Object>(maybe_script),
            isolate,
        );
        let mut info = ScriptPositionInfo::new();
        SharedFunctionInfo::ensure_source_positions_available(
            isolate,
            direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                JSFunction::shared(JSGeneratorObject::function(obj.arrow().arrow().arrow()).arrow()),
                isolate,
            ),
        );
        script::Script::get_position_info_script(
            script,
            JSGeneratorObject::source_position(obj.arrow().arrow().arrow()),
            &raw mut info,
            OffsetFlag::WithOffset,
        );
        {
            rt::local!(v = Location::construct_with_line_number(info.line, info.column));
            *v
        }
    }

    pub unsafe fn is_suspended(this: *mut Self) -> bool {
        JSGeneratorObject::is_suspended(Utils::open_direct_handle_generator_object(this).arrow().arrow().arrow())
    }

    pub unsafe fn cast(value: Local<Value>) -> Local<Self> {
        check!(Value::is_generator_object(Local::<Value>::arrow(&raw const value)), c"value->IsGeneratorObject()");
        to_api_handle::<Self>(Utils::open_direct_handle_data(Local::<Value>::deref(&raw const value) as *const Data))
    }
}

pub unsafe fn call_function_on(
    context: Local<Context>,
    function: Local<Function>,
    recv: Local<Value>,
    args: Vector<Local<Value>>,
    throw_on_side_effect: bool,
) -> MaybeLocal<Value> {
    let isolate = Isolate::Current();
    rt::object!(api_scope = PrepareForDebugInterfaceExecutionScope::construct(isolate, context));
    let self_ = Utils::open_handle_function(Local::<Function>::deref(&raw const function));
    let recv_obj = Utils::open_handle_data(Local::<Value>::deref(&raw const recv) as *const Data);
    let arguments = args.data() as *mut DirectHandle<objects::Object>;
    // Disable breaks in side-effect free mode.
    let _disable_break_scope = rt::scoped(DisableBreak::new(Isolate::debug(isolate), throw_on_side_effect));
    if throw_on_side_effect {
        Debug::start_side_effect_check_mode(Isolate::debug(isolate));
    }
    let result = Utils::to_maybe_local::<objects::Object, Value>(Execution::call(
        isolate,
        DirectHandle::<objects::Object>::from_handle_js_receiver(self_),
        DirectHandle::<objects::Object>::from_handle(recv_obj),
        ConstVector::<DirectHandle<objects::Object>>::with_data(arguments, args.size()),
    ));
    if throw_on_side_effect {
        Debug::stop_side_effect_check_mode(Isolate::debug(isolate));
    }
    PrepareForDebugInterfaceExecutionScope::escape_maybe(api_scope, result)
}

pub unsafe fn throw_side_effect_error(context: Local<Context>) {
    let isolate = Isolate::Current();
    rt::object!(api_scope = PrepareForDebugInterfaceExecutionScope::construct(isolate, context));
    let _disable_break_scope = rt::scoped(DisableBreak::new(Isolate::debug(isolate), true));
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_eval_error(Isolate::factory(isolate), MessageTemplate::NoSideEffectDebugEvaluate)
                .deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

pub unsafe fn evaluate_global(
    isolate: *mut v8_isolate::Isolate,
    source: Local<String>,
    mode: EvaluateGlobalMode,
    repl: bool,
) -> MaybeLocal<Value> {
    let i_isolate = isolate as *mut Isolate;
    let context = Utils::to_local::<NativeContext, Context>(Isolate::native_context(i_isolate));
    rt::object!(api_scope = PrepareForDebugInterfaceExecutionScope::construct(i_isolate, context));
    let repl_mode: REPLMode = if repl { REPLMode::Yes } else { REPLMode::No };
    let result = Utils::to_maybe_local_maybe_direct_handle::<objects::Object, Value>(DebugEvaluate::global(
        i_isolate,
        Utils::open_handle_ptr(Local::<String>::deref(&raw const source)),
        mode,
        repl_mode,
    ));
    PrepareForDebugInterfaceExecutionScope::escape_maybe(api_scope, result)
}

pub unsafe fn is_api_function_with_side_effects(value: Local<Value>) -> bool {
    if !Value::is_function(Local::<Value>::arrow(&raw const value)) {
        return false;
    }
    let function = Utils::open_direct_handle_function(Local::<Function>::deref(&value.as_function()));
    if !is_js_function_heap_object(function.deref().base) {
        return false;
    }
    let js_function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(function);
    if !SharedFunctionInfo::is_api_function(JSFunction::shared(js_function.arrow().arrow().arrow()).arrow()) {
        return false;
    }
    let info = SharedFunctionInfo::api_func_data(JSFunction::shared(js_function.arrow().arrow().arrow()).arrow());
    FunctionTemplateInfo::has_side_effects(info.arrow())
}

pub unsafe fn is_builtin_or_api_function(function: Local<Function>) -> bool {
    if function.base.base.is_empty() {
        return false;
    }
    let self_ = Utils::open_direct_handle_function(Local::<Function>::deref(&raw const function));
    if !is_js_function_heap_object(self_.deref().base) {
        return false;
    }
    let js_function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(self_);
    let shared = JSFunction::shared(js_function.arrow().arrow().arrow());
    (SharedFunctionInfo::has_builtin_id(shared.arrow())
        && SharedFunctionInfo::builtin_id(shared.arrow()) != builtin::CompileLazy)
        || SharedFunctionInfo::is_api_function(shared.arrow())
}

pub unsafe fn is_builtin_or_api_function_value(value: Local<Value>) -> bool {
    if value.base.base.is_empty() || !Value::is_function(Local::<Value>::arrow(&raw const value)) {
        return false;
    }
    is_builtin_or_api_function(value.as_function())
}

pub unsafe fn global_lexical_scope_names(v8_context: Local<Context>, names: *mut VectorStringGlobal) {
    let context = Utils::open_direct_handle_context(Local::<Context>::deref(&raw const v8_context));
    let isolate = Isolate::Current();
    let table = DirectHandle::<ScriptContextTable>::with_object(
        contexts::Context::script_context_table(
            contexts::Context::native_context(context.arrow().arrow().arrow() as *const contexts::Context).arrow()
                as *const contexts::Context,
        ),
        isolate,
    );
    let len =
        *SafeHeapObjectSize::value_move(&mut ScriptContextTable::length(table.arrow().arrow().arrow(), ACQUIRE_LOAD));
    for i in 0..len {
        let script_context = DirectHandle::<contexts::Context>::with_object(
            ScriptContextTable::get(table.arrow().arrow().arrow(), i),
            isolate,
        );
        let scope_info = DirectHandle::<ScopeInfo>::with_object(
            contexts::Context::scope_info(script_context.arrow().arrow().arrow()),
            isolate,
        );
        let range = ScopeInfo::iterate_local_names(scope_info);
        let mut begin = LocalNamesRange::<DirectHandle<ScopeInfo>>::begin(&raw const range);
        let end = LocalNamesRange::<DirectHandle<ScopeInfo>>::end(&raw const range);
        while ne::<DirectHandle<ScopeInfo>>(begin, end) {
            'next: {
                let it = LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::deref(&raw const begin);
                if ScopeInfo::variable_is_synthetic(LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::name(it)) {
                    break 'next;
                }
                VectorStringGlobal::emplace_back_7::<
                    *mut v8_isolate::Isolate,
                    Local<String>,
                    v8_isolate::Isolate,
                    Local<String>,
                >(
                    names,
                    &mut (isolate as *mut v8_isolate::Isolate),
                    &mut Utils::to_local_string(direct_handle_tagged::<Tagged<string::String>, string::String>(
                        LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::name(it),
                        isolate,
                    )),
                );
            }
            LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::inc(&raw mut begin);
        }
    }
}

pub unsafe fn set_return_value(v8_isolate: *mut v8_isolate::Isolate, value: Local<Value>) {
    let isolate = v8_isolate as *mut Isolate;
    Debug::set_return_value(
        Isolate::debug(isolate),
        Utils::open_direct_handle_data(Local::<Value>::deref(&raw const value) as *const Data).deref_object(),
    );
}

pub unsafe fn get_next_random_int64(v8_isolate: *mut v8_isolate::Isolate) -> isize {
    RandomNumberGenerator::next_int64(Isolate::random_number_generator(v8_isolate as *mut Isolate))
}

pub unsafe fn get_debugging_id(function: Local<Function>) -> i32 {
    let callable = Utils::open_direct_handle_function(Local::<Function>::deref(&raw const function));
    if !is_js_function_heap_object(callable.deref().base) {
        return DebugInfo::NO_DEBUGGING_ID;
    }
    let func = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(callable);
    let id = Debug::get_function_debugging_id(Isolate::debug(Isolate::Current()), func);
    id
}

pub unsafe fn set_function_breakpoint(function: Local<Function>, condition: Local<String>, id: *mut i32) -> bool {
    let callable = Utils::open_direct_handle_function(Local::<Function>::deref(&raw const function));
    if !is_js_function_heap_object(callable.deref().base) {
        return false;
    }
    let jsfunction = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(callable);
    let isolate = Isolate::Current();
    let condition_string: DirectHandle<string::String> = if condition.base.base.is_empty() {
        DirectHandle::<string::String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    } else {
        Utils::open_direct_handle_string(Local::<String>::deref(&raw const condition))
    };
    Debug::set_breakpoint_for_function(
        Isolate::debug(isolate),
        handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
            JSFunction::shared(jsfunction.arrow().arrow().arrow()),
            isolate,
        ),
        condition_string,
        id,
        BreakPointKind::Regular,
    )
}

impl PostponeInterruptsScope {
    pub unsafe fn construct(this: *mut Self, isolate: *mut v8_isolate::Isolate) {
        let p = rt::operator_new(size_of::<interrupts_scope::PostponeInterruptsScope>())
            as *mut interrupts_scope::PostponeInterruptsScope;
        interrupts_scope::PostponeInterruptsScope::construct(p, isolate as *mut Isolate, StackGuard::API_INTERRUPT);
        (*this).scope = unique_ptr::<
            interrupts_scope::PostponeInterruptsScope,
            default_delete<interrupts_scope::PostponeInterruptsScope>,
        >::with_p(p);
    }

    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<
            interrupts_scope::PostponeInterruptsScope,
            default_delete<interrupts_scope::PostponeInterruptsScope>,
        >::destroy_2::<()>(&raw mut (*this).scope);
    }
}

impl DisallowGarbageCollectionScope {
    pub unsafe fn construct(this: *mut Self) {
        DisallowGarbageCollectionInRelease::construct(
            &raw mut (*this).internal as *mut DisallowGarbageCollectionInRelease,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        DisallowGarbageCollectionInRelease::destroy(
            &raw mut (*this).internal as *mut DisallowGarbageCollectionInRelease,
        );
    }
}

impl DisableBreakScope {
    pub unsafe fn construct(this: *mut Self, isolate: *mut v8_isolate::Isolate) {
        (*this).scope = make_unique::<DisableBreak, unique_ptr<DisableBreak, default_delete<DisableBreak>>>(
            DisableBreak::new(Isolate::debug(isolate as *const Isolate), true),
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<DisableBreak, default_delete<DisableBreak>>::destroy_2::<()>(&raw mut (*this).scope);
    }
}

impl SideEffectCheckScope {
    pub unsafe fn construct(this: *mut Self, isolate: *mut v8_isolate::Isolate) {
        (*this).isolate = isolate as *mut Isolate;
        (*this).disable_break_scope = make_unique::<DisableBreak, unique_ptr<DisableBreak, default_delete<DisableBreak>>>(
            DisableBreak::new(Isolate::debug((*this).isolate), true),
        );
        Debug::start_side_effect_check_mode(Isolate::debug((*this).isolate));
    }
}

rt::forward!(SideEffectCheckScope as ConstructWithIsolate_2<v8_isolate::Isolate>: construct(this: *mut Self, isolate: *mut v8_isolate::Isolate) = Self::construct);

impl SideEffectCheckScope {
    pub unsafe fn destroy(this: *mut Self) {
        Debug::stop_side_effect_check_mode(Isolate::debug((*this).isolate));
        unique_ptr::<DisableBreak, default_delete<DisableBreak>>::destroy_2::<()>(&raw mut (*this).disable_break_scope);
    }
}

rt::forward!(SideEffectCheckScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl SideEffectCheckScope {
    pub unsafe fn is_active(isolate: *mut v8_isolate::Isolate) -> bool {
        Isolate::should_check_side_effects(isolate as *const Isolate)
    }
}

impl CoverageBlockData {
    pub unsafe fn start_offset(this: *const Self) -> i32 { (*(*this).block).start }

    pub unsafe fn end_offset(this: *const Self) -> i32 { (*(*this).block).end }

    pub unsafe fn count(this: *const Self) -> u32 { (*(*this).block).count }
}

impl CoverageFunctionData {
    pub unsafe fn start_offset(this: *const Self) -> i32 { (*(*this).function).start }

    pub unsafe fn end_offset(this: *const Self) -> i32 { (*(*this).function).end }

    pub unsafe fn count(this: *const Self) -> u32 { (*(*this).function).count }

    pub unsafe fn name(this: *const Self) -> MaybeLocal<String> {
        MaybeLocal::from_local(to_api_handle::<String>(DirectHandle::<objects::Object>::from_handle_string(
            (*(*this).function).name,
        )))
    }

    pub unsafe fn block_count(this: *const Self) -> usize {
        vector::<CoverageBlock, allocator<CoverageBlock>>::size(&raw const (*(*this).function).blocks)
    }

    pub unsafe fn has_block_coverage(this: *const Self) -> bool { (*(*this).function).has_block_coverage }

    pub unsafe fn get_block_data(this: *const Self, i: usize) -> CoverageBlockData {
        CoverageBlockData::new(
            vector::<CoverageBlock, allocator<CoverageBlock>>::at_mut(&raw mut (*(*this).function).blocks, i),
            <shared_ptr<debug_coverage::Coverage>>::new_copy((*this).coverage),
        )
    }
}

impl CoverageScriptData {
    pub unsafe fn get_script(this: *const Self) -> Local<Script> {
        to_api_handle::<Script>(DirectHandle::<objects::Object>::from_handle_script((*(*this).script).script))
    }

    pub unsafe fn function_count(this: *const Self) -> usize {
        vector::<CoverageFunction, allocator<CoverageFunction>>::size(&raw const (*(*this).script).functions)
    }

    pub unsafe fn get_function_data(this: *const Self, i: usize) -> CoverageFunctionData {
        CoverageFunctionData::new(
            vector::<CoverageFunction, allocator<CoverageFunction>>::at_mut(&raw mut (*(*this).script).functions, i),
            <shared_ptr<debug_coverage::Coverage>>::new_copy((*this).coverage),
        )
    }

    pub unsafe fn construct(this: *mut Self, index: usize, mut coverage: shared_ptr<debug_coverage::Coverage>) {
        let _coverage = rt::guard(&raw mut coverage);
        (*this).script = vector::<CoverageScript, allocator<CoverageScript>>::at_mut(
            coverage.arrow() as *mut vector<CoverageScript, allocator<CoverageScript>>,
            index,
        );
        (*this).coverage = <shared_ptr<debug_coverage::Coverage>>::new_move(&raw mut coverage);
    }
}

impl Coverage {
    pub unsafe fn script_count(this: *const Self) -> usize {
        vector::<CoverageScript, allocator<CoverageScript>>::size(
            (*this).coverage.arrow() as *const vector<CoverageScript, allocator<CoverageScript>>
        )
    }

    pub unsafe fn get_script_data(this: *const Self, i: usize) -> CoverageScriptData {
        rt::local!(
            v = CoverageScriptData::construct(i, <shared_ptr<debug_coverage::Coverage>>::new_copy((*this).coverage))
        );
        *v
    }

    pub unsafe fn collect_precise(isolate: *mut v8_isolate::Isolate) -> Self {
        Self::new(<shared_ptr<debug_coverage::Coverage>>::from_unique_ptr(
            &mut rt::scoped(debug_coverage::Coverage::collect_precise(isolate as *mut Isolate)).0,
        ))
    }

    pub unsafe fn collect_best_effort(isolate: *mut v8_isolate::Isolate) -> Self {
        Self::new(<shared_ptr<debug_coverage::Coverage>>::from_unique_ptr(
            &mut rt::scoped(debug_coverage::Coverage::collect_best_effort(isolate as *mut Isolate)).0,
        ))
    }

    pub unsafe fn collect_wasm_data(isolate: *mut v8_isolate::Isolate) -> Self {
        Self::new(<shared_ptr<debug_coverage::Coverage>>::from_unique_ptr(
            &mut rt::scoped(debug_coverage::Coverage::collect_wasm_data(isolate as *mut Isolate)).0,
        ))
    }

    pub unsafe fn select_mode(isolate: *mut v8_isolate::Isolate, mode: CoverageMode) {
        debug_coverage::Coverage::select_mode(isolate as *mut Isolate, mode);
    }
}

impl EphemeronTable {
    pub unsafe fn get(this: *mut Self, isolate: *mut v8_isolate::Isolate, key: Local<Value>) -> MaybeLocal<Value> {
        let i_isolate = isolate as *mut Isolate;
        let self_ = cast::<
            DirectHandle<EphemeronHashTable>,
            DirectHandle<EphemeronHashTable>,
            EphemeronHashTable,
            EphemeronHashTable,
        >(Utils::open_direct_handle_ephemeron_table(this));
        let internal_key = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const key) as *const Data);
        let value = DirectHandle::<objects::Object>::with_object_object(
            ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::lookup(
                self_.arrow().arrow().arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                internal_key,
            ),
            i_isolate,
        );
        if is_the_hole_object(value.deref_object()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_object(value))
    }

    pub unsafe fn set(
        this: *mut Self,
        isolate: *mut v8_isolate::Isolate,
        key: Local<Value>,
        value: Local<Value>,
    ) -> Local<Self> {
        let self_ =
            cast::<Handle<EphemeronHashTable>, Handle<EphemeronHashTable>, EphemeronHashTable, EphemeronHashTable>(
                Utils::open_handle_ephemeron_table(this),
            );
        let internal_key = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const key) as *const Data);
        let internal_value = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const value) as *const Data);
        let result = DirectHandle::<EphemeronHashTable>::from_handle(ObjectHashTableBase::<
            EphemeronHashTable,
            EphemeronHashTableShape,
        >::put(
            isolate as *mut Isolate,
            self_,
            internal_key,
            internal_value,
        ));
        to_api_handle::<Self>(DirectHandle::<objects::Object>::from_direct_handle_ephemeron_hash_table(result))
    }

    pub unsafe fn make(isolate: *mut v8_isolate::Isolate) -> Local<Self> {
        let i_isolate = isolate as *mut Isolate;
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let table = DirectHandle::<EphemeronHashTable>::from_handle(HashTable::<
            EphemeronHashTable,
            EphemeronHashTableShape,
        >::make(
            i_isolate,
            0,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        to_api_handle::<Self>(DirectHandle::<objects::Object>::from_direct_handle_ephemeron_hash_table(table))
    }
}

impl AccessorPair {
    pub unsafe fn getter(this: *mut Self) -> Local<Value> {
        let accessors = Utils::open_direct_handle_accessor_pair(this);
        let isolate = Isolate::Current();
        let getter = DirectHandle::<objects::Object>::with_object_object(
            struct_::AccessorPair::getter(accessors.arrow().arrow().arrow()),
            isolate,
        );
        Utils::to_local_object(getter)
    }

    pub unsafe fn setter(this: *mut Self) -> Local<Value> {
        let accessors = Utils::open_direct_handle_accessor_pair(this);
        let isolate = Isolate::Current();
        let setter = DirectHandle::<objects::Object>::with_object_object(
            struct_::AccessorPair::setter(accessors.arrow().arrow().arrow()),
            isolate,
        );
        Utils::to_local_object(setter)
    }

    pub unsafe fn is_accessor_pair(that: Local<Value>) -> bool {
        is_accessor_pair(
            Utils::open_direct_handle_data(Local::<Value>::deref(&raw const that) as *const Data).deref_object(),
        )
    }
}

pub unsafe fn get_message_from_promise(p: Local<Promise>) -> MaybeLocal<Message> {
    let promise = Utils::open_direct_handle_promise(Local::<Promise>::deref(&raw const p));
    let isolate = Isolate::Current();
    let key = DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::promise_debug_message_symbol::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    let maybe_message = DirectHandle::<objects::Object>::from_handle(JSReceiver::get_data_property_isolate(
        isolate,
        DirectHandle::<JSReceiver>::from_direct_handle_js_promise(promise),
        DirectHandle::<name::Name>::from_direct_handle_symbol(key),
        AllowAllocation::new(true),
    ));
    if !is_js_message_object(maybe_message.deref_object()) {
        return MaybeLocal::new();
    }
    MaybeLocal::from_local(to_api_handle::<Message>(
        DirectHandle::<objects::Object>::from_direct_handle_js_message_object(cast::<
            DirectHandle<objects::Object>,
            DirectHandle<JSMessageObject>,
            JSMessageObject,
            objects::Object,
        >(maybe_message)),
    ))
}

pub unsafe fn record_async_stack_tagging_create_task_call(v8_isolate: *mut v8_isolate::Isolate) {
    let isolate = v8_isolate as *mut Isolate;
    Isolate::count_usage(isolate, UseCounterFeature::AsyncStackTaggingCreateTaskCall);
}

pub unsafe fn get_isolate_id(v8_isolate: *mut v8_isolate::Isolate) -> usize {
    let isolate = v8_isolate as *mut Isolate;
    Debug::isolate_id(Isolate::debug(isolate))
}

pub unsafe fn set_isolate_id(v8_isolate: *mut v8_isolate::Isolate, id: usize) {
    let isolate = v8_isolate as *mut Isolate;
    Debug::set_isolate_id(Isolate::debug(isolate), id);
}

impl PropertyIterator {
    /// Creating a PropertyIterator can potentially throw an exception.
    /// The returned std::unique_ptr is empty iff that happens.
    pub unsafe fn create(
        context: Local<Context>,
        object: Local<Object>,
        skip_indices: bool,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let isolate = Isolate::Current();
        if Isolate::is_execution_terminating(isolate) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::object!(call_depth_scope = CallDepthScope::<false>::construct_with_context(isolate, context));
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
            unique_ptr<DebugPropertyIterator, default_delete<DebugPropertyIterator>>,
            DebugPropertyIterator,
        >(
            &mut rt::scoped(DebugPropertyIterator::create(
                isolate,
                Utils::open_direct_handle_object(Local::<Object>::deref(&raw const object)),
                skip_indices,
            ))
            .0,
        )
    }
}

impl DebugPropertyIterator {
    pub unsafe fn advance(this: *mut Self) -> Maybe<bool> {
        if Isolate::is_execution_terminating((*this).isolate) {
            return Maybe::<bool>::new();
        }
        let context = Utils::to_local_native_context(direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(
            contexts::Context::native_context(Isolate::context((*this).isolate).arrow()),
            (*this).isolate,
        ));
        rt::object!(call_depth_scope = CallDepthScope::<false>::construct_with_context((*this).isolate, context));
        if !Self::advance_internal(this) {
            return Maybe::<bool>::new();
        }
        just::<bool>(true)
    }
}
