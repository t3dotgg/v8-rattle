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
use crate::include::v8_maybe::{Maybe, New, just, just_5, just_copy, nothing};
use crate::include::v8_message::{Message, ScriptOrigin, ScriptOriginOptions};
use crate::include::v8_object::Object;
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{Name, String};
use crate::include::v8_promise::Promise;
use crate::include::v8_script::{CompilationDetails, NoCacheReason, ScriptCompiler, UnboundScript};
use crate::include::v8_value::Value;
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp};
use crate::lib::functional::{function_2, function_41};
use crate::lib::iterator::__wrap_iter;
use crate::lib::map::MapI32UnorderedSet;
use crate::lib::memory::{allocator, default_delete, make_unique, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalScriptOrigin};
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{VectorScriptGlobal, VectorStringGlobal, vector};
use crate::src::api::api::{
    CallDepthScope, EnterV8BasicScope, EnterV8NoScriptNoExceptionScope, PrepareForDebugInterfaceExecutionScope, Utils,
    to_api_handle,
};
use crate::src::base::enum_set::BreakReasons;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::base::vector::Vector;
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
use crate::src::copies::lib::functional::function;
use crate::src::date::date::{ToDateStringMode, to_date_string};
use crate::src::debug::{debug, debug_coverage, debug_wasm_objects, interface_types};
use crate::src::debug::debug::{BreakLocation, BreakPointKind, DisableBreak, ExceptionBreakType, IgnoreBreakMode};
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript};
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_property_iterator::DebugPropertyIterator;
use crate::src::debug::debug_stack_trace_iterator::DebugStackTraceIterator;
use crate::src::debug::debug_wasm_objects::get_wasm_function_debug_name;
use crate::src::debug::interface_types::{
    ConsoleCallArguments, ConsoleDelegate, CoverageMode, DebugAsyncActionType, Location,
};
use crate::src::execution::interrupts_scope;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::JSFunctionBuilder;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope};
use crate::src::init::v8::V8;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::{contexts, objects, script, string};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{CastTraitsImpl, cast, is};
use crate::src::objects::contexts::{NativeContext, ScriptContextTable};
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::hash_table::{EphemeronHashTable, EphemeronHashTableShape, HashTable, ObjectHashTableBase};
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_pair, is_js_bound_function_heap_object, is_js_function_heap_object,
    is_js_global_proxy_heap_object, is_js_message_object, is_script, is_string, is_string_heap_object,
    is_wasm_value_object,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_objects::{JSDate, JSMessageObject, JSReceiver};
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::CastTraitsCppGCManagedBase;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_the_hole_object;
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::property_details::PRIVATE_NAMES_ONLY;
use crate::src::objects::scope_info::{ScopeInfo, ne};
use crate::src::objects::script::{OffsetFlag, ScriptCompilationState, ScriptIterator, ScriptPositionInfo, ScriptType};
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoScriptIterator};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::Union;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::code_serializer::AlignedCachedData;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::wasm::{wasm_disassembler, wasm_objects};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_disassembler::disassemble_wasm_module;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmDebugSymbolsType, get_containing_wasm_function};
use crate::src::wasm::wasm_objects::{WasmExportedFunctionData, WasmTrustedInstanceData};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::src::api::api::LINE_OFFSET_NOT_FOUND;
#[cfg(feature = "libv8.so")]
use crate::imports::LINE_OFFSET_NOT_FOUND;
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::MAX_INT, src::objects::heap_object::is_context, src::objects::heap_object::is_js_function,
    src::objects::heap_object::is_js_receiver,
};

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
    pub vptr: Ptr<rt::Table>,
}

impl DisassemblyCollector {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(DISASSEMBLY_COLLECTOR_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn reserve_line_count(&self, count: usize) {
        ((*self.p().cast::<Ptr<DisassemblyCollectorVtable>>()).reserve_line_count)(self.p().raw(), count)
    }

    #[inline(always)]
    pub unsafe fn add_line(&self, src: Ptr<i8>, length: usize, bytecode_offset: u32) {
        ((*self.p().cast::<Ptr<DisassemblyCollectorVtable>>()).add_line)(
            self.p().raw(),
            src.raw(),
            length,
            bytecode_offset,
        )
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
        type_info: ptr::null(),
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
    pub external_url: span<i8>,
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
    pub vptr: Ptr<rt::Table>,
}

impl DebugDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(DEBUG_DELEGATE_VTABLE)) } }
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
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn dyn_script_compiled(&self, script: Local<Script>, has_compile_error: bool) {
        ((*self.p().cast::<Ptr<DebugDelegateVtable>>()).script_compiled)(
            self.p().raw(),
            rt::same_bytes(script),
            has_compile_error,
        )
    }

    #[inline]
    pub unsafe fn script_compiled(&self, script: Local<Script>, has_compile_error: bool) {}

    #[inline(always)]
    pub unsafe fn dyn_break_program_requested(
        &self,
        paused_context: Local<Context>,
        inspector_break_points_hit: Ptr<vector<i32, allocator<i32>>>,
        break_reasons: BreakReasons,
    ) {
        ((*self.p().cast::<Ptr<DebugDelegateVtable>>()).break_program_requested)(
            self.p().raw(),
            rt::same_bytes(paused_context),
            inspector_break_points_hit.raw(),
            rt::same_bytes(break_reasons),
        )
    }

    /// |inspector_break_points_hit| contains id of breakpoints installed with
    /// debug::Script::set_breakpoint API.
    #[inline]
    pub unsafe fn break_program_requested(
        &self,
        paused_context: Local<Context>,
        inspector_break_points_hit: Ptr<vector<i32, allocator<i32>>>,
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
        &self,
        paused_context: Local<Context>,
        instrumentation_id: i32,
    ) -> ActionAfterInstrumentation {
        ActionAfterInstrumentation::from_raw(((*self.p().cast::<Ptr<DebugDelegateVtable>>()).break_on_instrumentation)(
            self.p().raw(),
            rt::same_bytes(paused_context),
            instrumentation_id,
        ))
    }

    #[inline]
    pub unsafe fn break_on_instrumentation(
        &self,
        paused_context: Local<Context>,
        instrumentation_id: i32,
    ) -> ActionAfterInstrumentation {
        ActionAfterInstrumentation::PauseIfBreakpointsHit
    }

    #[inline(always)]
    pub unsafe fn dyn_exception_thrown(
        &self,
        paused_context: Local<Context>,
        exception: Local<Value>,
        promise: Local<Value>,
        is_uncaught: bool,
        exception_type: ExceptionType,
    ) {
        ((*self.p().cast::<Ptr<DebugDelegateVtable>>()).exception_thrown)(
            self.p().raw(),
            rt::same_bytes(paused_context),
            rt::same_bytes(exception),
            rt::same_bytes(promise),
            is_uncaught,
            exception_type as u32,
        )
    }

    #[inline]
    pub unsafe fn exception_thrown(
        &self,
        paused_context: Local<Context>,
        exception: Local<Value>,
        promise: Local<Value>,
        is_uncaught: bool,
        exception_type: ExceptionType,
    ) {
    }

    #[inline(always)]
    pub unsafe fn dyn_is_function_blackboxed(
        &self,
        script: Local<Script>,
        start: Ptr<Location>,
        end: Ptr<Location>,
    ) -> bool {
        ((*self.p().cast::<Ptr<DebugDelegateVtable>>()).is_function_blackboxed)(
            self.p().raw(),
            rt::same_bytes(script),
            start.raw(),
            end.raw(),
        )
    }

    #[inline]
    pub unsafe fn is_function_blackboxed(
        &self,
        script: Local<Script>,
        start: Ptr<Location>,
        end: Ptr<Location>,
    ) -> bool {
        false
    }

    #[inline(always)]
    pub unsafe fn dyn_should_be_skipped(&self, script: Local<Script>, line: i32, column: i32) -> bool {
        ((*self.p().cast::<Ptr<DebugDelegateVtable>>()).should_be_skipped)(
            self.p().raw(),
            rt::same_bytes(script),
            line,
            column,
        )
    }

    #[inline]
    pub unsafe fn should_be_skipped(&self, script: Local<Script>, line: i32, column: i32) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_should_enter_function(
        &self,
        script: Local<Script>,
        start: Ptr<Location>,
        end: Ptr<Location>,
    ) -> bool {
        ((*self.p().cast::<Ptr<DebugDelegateVtable>>()).should_enter_function)(
            self.p().raw(),
            rt::same_bytes(script),
            start.raw(),
            end.raw(),
        )
    }

    /// Only called during a StepOver prepared with {enter_functions}. Returns
    /// whether the step should enter the function spanning [start, end).
    #[inline]
    pub unsafe fn should_enter_function(
        &self,
        script: Local<Script>,
        start: Ptr<Location>,
        end: Ptr<Location>,
    ) -> bool {
        false
    }

    #[inline(always)]
    pub unsafe fn dyn_breakpoint_condition_evaluated(
        &self,
        context: Local<Context>,
        breakpoint_id: i32,
        exception_thrown: bool,
        exception: Local<Value>,
    ) {
        ((*self.p().cast::<Ptr<DebugDelegateVtable>>()).breakpoint_condition_evaluated)(
            self.p().raw(),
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
        &self,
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
    type_info: ptr::null(),
    slots: DebugDelegateVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        script_compiled: |p0, p1, p2| unsafe { (*p0).script_compiled(rt::same_bytes(p1), p2) },
        break_program_requested: |p0, p1, p2, p3| unsafe {
            (*p0).break_program_requested(rt::same_bytes(p1), Ptr::new(p2), rt::same_bytes(p3))
        },
        break_on_instrumentation: |p0, p1, p2| unsafe { (*p0).break_on_instrumentation(rt::same_bytes(p1), p2) as i32 },
        exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).exception_thrown(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                ExceptionType::from_raw(p5),
            )
        },
        is_function_blackboxed: |p0, p1, p2, p3| unsafe {
            (*p0).is_function_blackboxed(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        should_be_skipped: |p0, p1, p2, p3| unsafe { (*p0).should_be_skipped(rt::same_bytes(p1), p2, p3) },
        should_enter_function: |p0, p1, p2, p3| unsafe {
            (*p0).should_enter_function(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
            (*p0).breakpoint_condition_evaluated(rt::same_bytes(p1), p2, p3, rt::same_bytes(p4))
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncEventDelegate {
    pub vptr: Ptr<rt::Table>,
}

impl AsyncEventDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(ASYNC_EVENT_DELEGATE_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn async_event_occurred(
        &self,
        type_: DebugAsyncActionType,
        id: i32,
        is_blackboxed: bool,
        skip_frame_count: i32,
    ) {
        ((*self.p().cast::<Ptr<AsyncEventDelegateVtable>>()).async_event_occurred)(
            self.p().raw(),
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
        type_info: ptr::null(),
        slots: AsyncEventDelegateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub unsafe fn destroy(&self) { self.coverage.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageBlockData {
    pub block: Ptr<CoverageBlock>,
    pub coverage: shared_ptr<debug_coverage::Coverage>,
}

impl CoverageBlockData {
    #[inline]
    pub unsafe fn new(block: Ptr<CoverageBlock>, mut coverage: shared_ptr<debug_coverage::Coverage>) -> Self {
        let _coverage = rt::guard(coverage.p());
        Self { block, coverage: shared_ptr::new_move(coverage.p()) }
    }
}

impl rt::Destroy for CoverageBlockData {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageBlockData) { CoverageBlockData::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageFunctionData {
    pub function: Ptr<CoverageFunction>,
    pub coverage: shared_ptr<debug_coverage::Coverage>,
}

impl CoverageFunctionData {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().function = other.function;
        self.coverage.assign_move(other.coverage.p());
        self.p()
    }

    #[inline]
    pub unsafe fn new(function: Ptr<CoverageFunction>, mut coverage: shared_ptr<debug_coverage::Coverage>) -> Self {
        let _coverage = rt::guard(coverage.p());
        Self { function, coverage: shared_ptr::new_move(coverage.p()) }
    }
}

impl rt::Destroy for CoverageFunctionData {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageFunctionData) { CoverageFunctionData::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageScriptData {
    pub script: Ptr<CoverageScript>,
    pub coverage: shared_ptr<debug_coverage::Coverage>,
}

impl rt::Destroy for CoverageScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageScriptData) { CoverageScriptData::destroy(&*this) }
}

impl CoverageBlockData {
    #[inline]
    pub unsafe fn destroy(&self) { self.coverage.destroy(); }
}

impl CoverageFunctionData {
    #[inline]
    pub unsafe fn destroy(&self) { self.coverage.destroy(); }
}

impl CoverageScriptData {
    #[inline]
    pub unsafe fn destroy(&self) { self.coverage.destroy(); }
}

impl Coverage {
    #[inline]
    pub unsafe fn new(mut coverage: shared_ptr<debug_coverage::Coverage>) -> Self {
        let _coverage = rt::guard(coverage.p());
        Self { coverage: shared_ptr::new_move(coverage.p()) }
    }
}

impl rt::Destroy for Coverage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Coverage) { Coverage::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeIterator {
    pub vptr: Ptr<rt::Table>,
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
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(SCOPE_ITERATOR_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ScopeIteratorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
    pub unsafe fn done(&self) -> bool { ((*self.p().cast::<Ptr<ScopeIteratorVtable>>()).done)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn advance(&self) { ((*self.p().cast::<Ptr<ScopeIteratorVtable>>()).advance)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn get_type(&self) -> ScopeIteratorScopeType {
        ScopeIteratorScopeType::from_raw(((*self.p().cast::<Ptr<ScopeIteratorVtable>>()).get_type)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn get_object(&self) -> Local<Object> {
        ((*self.p().cast::<Ptr<ScopeIteratorVtable>>()).get_object)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn get_function_debug_name(&self) -> Local<Value> {
        ((*self.p().cast::<Ptr<ScopeIteratorVtable>>()).get_function_debug_name)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn get_script_id(&self) -> i32 {
        ((*self.p().cast::<Ptr<ScopeIteratorVtable>>()).get_script_id)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn has_location_info(&self) -> bool {
        ((*self.p().cast::<Ptr<ScopeIteratorVtable>>()).has_location_info)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn get_start_location(&self) -> Location {
        ((*self.p().cast::<Ptr<ScopeIteratorVtable>>()).get_start_location)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn get_end_location(&self) -> Location {
        ((*self.p().cast::<Ptr<ScopeIteratorVtable>>()).get_end_location)(self.p().raw())
    }

    /// Whether the scope declares any variables and whether their values are
    /// available.
    #[inline(always)]
    pub unsafe fn get_variable_info(&self) -> ScopeIteratorVariableInfo {
        ScopeIteratorVariableInfo::from_raw(((*self.p().cast::<Ptr<ScopeIteratorVtable>>()).get_variable_info)(
            self.p().raw(),
        ))
    }

    #[inline(always)]
    pub unsafe fn set_variable_value(&self, name: Local<String>, value: Local<Value>) -> bool {
        ((*self.p().cast::<Ptr<ScopeIteratorVtable>>()).set_variable_value)(
            self.p().raw(),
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
    type_info: ptr::null(),
    slots: ScopeIteratorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIterator {
    pub vptr: Ptr<rt::Table>,
}

impl StackTraceIterator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(STACK_TRACE_ITERATOR_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StackTraceIteratorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
        type_info: ptr::null(),
        slots: StackTraceIteratorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    unsafe fn destroy(this: *mut PostponeInterruptsScope) { PostponeInterruptsScope::destroy(&*this) }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct DisallowGarbageCollectionScope {
    pub internal: [i8; Internals::DISALLOW_GARBAGE_COLLECTION_SIZE as usize],
}

impl rt::Destroy for DisallowGarbageCollectionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowGarbageCollectionScope) { DisallowGarbageCollectionScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableBreakScope {
    pub scope: unique_ptr<DisableBreak, default_delete<DisableBreak>>,
}

impl rt::Destroy for DisableBreakScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableBreakScope) { DisableBreakScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SideEffectCheckScope {
    pub isolate: Ptr<Isolate>,
    pub disable_break_scope: unique_ptr<DisableBreak, default_delete<DisableBreak>>,
}

impl rt::Destroy for SideEffectCheckScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SideEffectCheckScope) { SideEffectCheckScope::destroy(&*this) }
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
    pub unsafe fn set_enumerable(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn has_enumerable(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_enumerable(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 1, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn configurable(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_configurable(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 2, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn has_configurable(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_configurable(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 3, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn writable(&self) -> bool { rt::bits_get(&raw const self.bits, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_writable(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 4, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn has_writable(&self) -> bool { rt::bits_get(&raw const self.bits, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_writable(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 5, 1, value as u8)
    }
}

impl PropertyDescriptor {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0, value: Local::new(), get: Local::new(), set: Local::new() } }
}

rt::forward!(PropertyDescriptor as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyIterator {
    pub vptr: Ptr<rt::Table>,
}

impl PropertyIterator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(PROPERTY_ITERATOR_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PropertyIteratorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
    type_info: ptr::null(),
    slots: PropertyIteratorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmValueObject {
    pub _empty: u8,
}

pub unsafe fn set_context_id(context: Local<Context>, id: i32) {
    let v8_context = Utils::open_direct_handle_context(context.deref());
    let i_isolate = Isolate::Current();
    Utils::api_check(
        !i_isolate.serializer_enabled(),
        c"v8::debug::SetContextId".p(),
        c"Cannot set debug context ID while creating a snapshot".p(),
    );
    v8_context.set_debug_context_id(TaggedUnion::from_tagged_smi(Smi::from_int(id)));
}

pub unsafe fn get_context_id(context: Local<Context>) -> i32 {
    let v8_context = Utils::open_direct_handle_context(context.deref());
    let value = v8_context.debug_context_id().base;
    if is_smi_object(value) { Smi::to_int(value) } else { 0 }
}

pub unsafe fn set_inspector(isolate: Ptr<v8_isolate::Isolate>, inspector: Ptr<V8Inspector>) {
    let i_isolate = isolate.cast::<Isolate>();
    // Setting a passive V8Inspector pointer is allowed during snapshot creation
    // (e.g. Blink's v8_context_snapshot_generator creates MainThreadDebugger).
    // It does not allocate global/eternal handles or activate Debug.
    if inspector.is_null() {
        i_isolate.set_inspector(Ptr::null());
    } else {
        i_isolate.set_inspector(inspector);
    }
}

pub unsafe fn get_inspector(isolate: Ptr<v8_isolate::Isolate>) -> Ptr<V8Inspector> {
    let i_isolate = isolate.cast::<Isolate>();
    i_isolate.inspector()
}

pub unsafe fn get_bigint_string_presentation_handle(
    i_isolate: Ptr<Isolate>,
    i_bigint: DirectHandle<BigInt>,
) -> Handle_2<string::String> {
    // For large BigInts computing the decimal string representation
    // can take a long time, so we go with hexadecimal in that case.
    let mut radix: i32 = if i_bigint.words64_count() > (100i32 * 1000) as u32 { 16 } else { 10 };
    let mut string_value = Handle_2::<string::String>::new();
    {
        rt::object!(try_catch = TryCatch::construct(i_isolate.cast()));
        if !BigInt::to_string(i_isolate, i_bigint, radix, ShouldThrow::DontThrow).to_handle(string_value.p()) {
            // If ToString was interrupted by a termination request, clear the
            // internal termination exception from V8 so subsequent allocations do
            // not fail, but re-arm the stack guard so that termination will be
            // delivered at the next interrupt check. Reset the local TryCatch so
            // its destructor does not propagate the cleared termination to an
            // enclosing TryCatch handler.
            if i_isolate.is_execution_terminating() {
                i_isolate.clear_internal_exception();
                i_isolate.stack_guard().request_terminate_execution();
            }
            try_catch.reset();
            // Retry with radix 16. Power-of-two radix conversion in the bigint
            // processor uses the linear base-case algorithm which does not check
            // interrupt_requested() and therefore cannot be interrupted.
            radix = 16;
            if !BigInt::to_string(i_isolate, i_bigint, radix, ShouldThrow::DontThrow).to_handle(string_value.p()) {
                return Handle_2::from_handle(i_isolate.factory().empty_string());
            }
        }
    }
    if radix == 16 {
        if i_bigint.is_negative() {
            string_value = i_isolate
                .factory()
                .new_cons_string_left_handle(
                    i_isolate.factory().new_string_from_ascii_checked(c"-0x".p(), AllocationType::Young),
                    i_isolate.factory().new_proper_sub_string(
                        DirectHandle::from_handle(string_value),
                        1,
                        string_value.length(),
                    ),
                    AllocationType::Young,
                )
                .to_handle_checked();
        } else {
            string_value = i_isolate
                .factory()
                .new_cons_string_left_handle(
                    i_isolate.factory().new_string_from_ascii_checked(c"0x".p(), AllocationType::Young),
                    string_value,
                    AllocationType::Young,
                )
                .to_handle_checked();
        }
    }
    string_value
}

pub unsafe fn get_bigint_string_value(
    isolate: Ptr<v8_isolate::Isolate>,
    bigint: Local<v8_primitive::BigInt>,
) -> Local<String> {
    let i_isolate = isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    let i_bigint = Utils::open_direct_handle_bigint(bigint.deref());
    let string_value =
        <DirectHandle<string::String>>::from_handle(get_bigint_string_presentation_handle(i_isolate, i_bigint));
    Utils::to_local_string(string_value)
}

pub unsafe fn get_bigint_description(
    isolate: Ptr<v8_isolate::Isolate>,
    bigint: Local<v8_primitive::BigInt>,
) -> Local<String> {
    let i_isolate = isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    let i_bigint = Utils::open_direct_handle_bigint(bigint.deref());
    let string_value = get_bigint_string_presentation_handle(i_isolate, i_bigint);
    let description = <DirectHandle<string::String>>::from_handle(
        i_isolate
            .factory()
            .new_cons_string_string(string_value, i_isolate.factory().n_string_2(), AllocationType::Young)
            .to_handle_checked(),
    );
    Utils::to_local_string(description)
}

/// Returns a debug string representation of the date.
pub unsafe fn get_date_description(date: Local<Date>) -> Local<String> {
    let receiver = Utils::open_direct_handle_object(date.deref().cast());
    let jsdate = cast::<JSDate, JSReceiver, _, DirectHandle<JSDate>>(receiver);
    let i_isolate = Isolate::Current();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    rt::object!(SmallVector<i8, 128>, buffer = to_date_string(jsdate.value(), i_isolate.date_cache(), ToDateStringMode::LocalDateAndTime));
    Utils::to_local::<string::String, _, String>(
        i_isolate
            .factory()
            .new_string_from_utf8(string_view::with_value(buffer.data_mut(), buffer.size()), AllocationType::Young)
            .to_handle_checked(),
    )
}

pub unsafe fn get_function_description(function: Local<Function>) -> Local<String> {
    let receiver = Utils::open_handle_function(function.deref());
    let i_isolate = Isolate::Current();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
    if is_js_bound_function_heap_object(receiver.deref().base) {
        return Utils::to_local_string(JSBoundFunction::to_string(
            i_isolate,
            DirectHandle::from_handle(cast::<JSBoundFunction, JSReceiver, _, Handle_2<JSBoundFunction>>(receiver)),
        ));
    }
    if is_js_function_heap_object(receiver.deref().base) {
        let js_function = cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(receiver);
        if js_function.shared().has_wasm_exported_function_data(IsolateForSandbox::from_isolate(i_isolate)) {
            let function_data = <DirectHandle<WasmExportedFunctionData>>::with_object(
                js_function.shared().wasm_exported_function_data(),
                i_isolate,
            );
            let func_index = function_data.function_index();
            let instance_data =
                <DirectHandle<WasmTrustedInstanceData>>::with_object(function_data.instance_data(), i_isolate);
            let debug_name = get_wasm_function_debug_name(i_isolate, instance_data, func_index as u32);
            rt::local!(builder = IncrementalStringBuilder::construct(i_isolate));
            builder.append_c_string_literal::<10, 10>(Ptr::new(rt::literal(b"function \0")));
            builder.append_string_string(debug_name);
            builder.append_c_string_literal::<21, 21>(Ptr::new(rt::literal(b"() { [native code] }\0")));
            return Utils::to_local_string(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked());
        }
        let mut fun_str = <DirectHandle<string::String>>::new();
        if JSFunction::to_string(i_isolate, DirectHandle::from_handle(js_function), ShouldThrow::DontThrow)
            .to_handle(fun_str.p())
        {
            return Utils::to_local_string(fun_str);
        }
    }
    Utils::to_local::<InternalizedString, _, String>(i_isolate.factory().function_native_code_string())
}

pub unsafe fn set_break_on_next_function_call(isolate: Ptr<v8_isolate::Isolate>) {
    let i_isolate = isolate.cast::<Isolate>();
    i_isolate.debug().set_break_on_next_function_call();
}

pub unsafe fn clear_break_on_next_function_call(isolate: Ptr<v8_isolate::Isolate>) {
    let i_isolate = isolate.cast::<Isolate>();
    i_isolate.debug().clear_break_on_next_function_call();
}

/// Returns array of internal properties specific to the value type. Result has
/// the following format: [<name>, <value>,...,<name>, <value>]. Result array
/// will be allocated in the current context.
pub unsafe fn get_internal_properties(v8_isolate: Ptr<v8_isolate::Isolate>, value: Local<Value>) -> MaybeLocal<Array> {
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    let val = Utils::open_direct_handle_data(value.deref().cast());
    let mut result = <DirectHandle<JSArray>>::new();
    if !Runtime::get_internal_properties(isolate, val).to_handle_direct_handle(result.p()) {
        return MaybeLocal::new();
    }
    MaybeLocal::from_local(Utils::to_local_js_array(result))
}

pub unsafe fn for_each_context_local(
    isolate: Ptr<Isolate>,
    context: DirectHandle<contexts::Context>,
    var_mode_filter: Ptr<function>,
    flag_filter: Ptr<function_2<u8>>,
    context_local_it: Ptr<function_41>,
) {
    let scope_info = <DirectHandle<ScopeInfo>>::with_object(context.scope_info(), isolate);
    let range = ScopeInfo::iterate_local_names(scope_info);
    let begin = range.begin();
    let end = range.end();
    while ne(begin, end) {
        'next: {
            let it = begin.deref();
            let name = Handle_2::with_object(it.name(), isolate);
            let mode = scope_info.context_local_mode(it.index());
            if !var_mode_filter.call(mode) {
                break 'next;
            }
            let flag = scope_info.context_local_is_static_flag(it.index());
            if !flag_filter.call_2::<_, bool>(flag) {
                break 'next;
            }
            let context_index = scope_info.context_header_length().wrapping_add(it.index());
            let slot_value = Handle::<objects::Object>::with_object_object(context.get_no_cell(context_index), isolate);
            context_local_it.call_variable_mode(mode, name, slot_value);
        }
        begin.inc();
    }
}

pub unsafe fn get_private_members(
    context: Local<Context>,
    object: Local<Object>,
    filter: i32,
    mut names_out: Ptr<LocalVector<Value>>,
    mut values_out: Ptr<LocalVector<Value>>,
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
    let instance_filter = |flag: IsStaticFlag| matches!(flag, IsStaticFlag::NotStatic);
    let static_filter = |flag: IsStaticFlag| matches!(flag, IsStaticFlag::Static);
    let receiver = Utils::open_direct_handle_object(object.deref());
    let key_filter = PRIVATE_NAMES_ONLY;
    let mut keys = <DirectHandle<FixedArray>>::new();
    if !KeyAccumulator::get_keys_isolate(
        isolate,
        receiver,
        KeyCollectionMode::OwnOnly,
        key_filter,
        GetKeysConversion::ConvertToString,
        false,
        false,
    )
    .to_direct_handle_direct_handle_ptr(keys.p())
    {
        rt::dcheck!(isolate.has_exception());
        return false;
    }
    // Estimate number of private fields and private instance methods/accessors.
    let mut private_entries_count: i32 = 0;
    let count_private_entry = GetPrivateMembersClosure { private_entries_count: private_entries_count.p() };
    let keys_len = *Ptr::to(&mut keys.ulength()).value_move();
    for i in 0..keys_len {
        // Exclude the private brand symbols.
        let key = <DirectHandle<Symbol>>::with_object(
            cast::<Symbol, objects::Object, _, Tagged<Symbol>>(keys.get(i)),
            isolate,
        );
        if key.is_private_brand() {
            if include_methods_or_accessors {
                let mut value = DirectHandle::<objects::Object, Handle<objects::Object>>::new();
                if !objects::Object::get_property_isolate(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(receiver),
                    DirectHandle::from_direct_handle_symbol(key),
                )
                .to_direct_handle(value.p())
                {
                    return false;
                }
                let value_context = <DirectHandle<contexts::Context>>::with_object(
                    cast::<contexts::Context, objects::Object, _, Tagged<contexts::Context>>(value.deref_object()),
                    isolate,
                );
                rt::object!(t = function::construct(var_mode_filter));
                rt::scoped!(function_2<u8>, t_3 = rt::function!(instance_filter(_)));
                rt::object!(function_41, t_2 = function_41::construct::<GetPrivateMembersClosure>(count_private_entry));
                for_each_context_local(isolate, value_context, t, t_3.p(), t_2);
            }
        } else if include_fields {
            private_entries_count = private_entries_count.wrapping_add(1);
        }
    }
    // Estimate number of static private methods/accessors for classes.
    let mut has_static_private_methods_or_accessors = false;
    if include_methods_or_accessors {
        if is_js_function_heap_object(receiver.deref().base) {
            let func = <DirectHandle<JSFunction>>::with_object(
                cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(receiver.deref()),
                isolate,
            );
            let shared = <DirectHandle<SharedFunctionInfo>>::with_object(func.shared(), isolate);
            if shared.is_class_constructor() && shared.has_static_private_methods_or_accessors() {
                has_static_private_methods_or_accessors = true;
                let func_context = <DirectHandle<contexts::Context>>::with_object(func.context(), isolate);
                rt::object!(t = function::construct(var_mode_filter));
                rt::scoped!(function_2<u8>, t_2 = rt::function!(static_filter(_)));
                rt::object!(function_41, t_3 = function_41::construct::<GetPrivateMembersClosure>(count_private_entry));
                for_each_context_local(isolate, func_context, t, t_2.p(), t_3);
            }
        }
    }
    rt::dcheck!(names_out.empty());
    names_out.reserve(private_entries_count as usize);
    rt::dcheck!(values_out.empty());
    values_out.reserve(private_entries_count as usize);
    let add_private_entry = GetPrivateMembersClosure_2 { names_out: names_out.p(), values_out: values_out.p() };
    if has_static_private_methods_or_accessors {
        let receiver_context = <DirectHandle<contexts::Context>>::with_object(
            cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(receiver.deref()).context(),
            isolate,
        );
        rt::object!(t = function::construct(var_mode_filter));
        rt::scoped!(function_2<u8>, t_2 = rt::function!(static_filter(_)));
        rt::object!(function_41, t_3 = function_41::construct::<GetPrivateMembersClosure_2>(add_private_entry));
        for_each_context_local(isolate, receiver_context, t, t_2.p(), t_3);
    }
    for i in 0..keys_len {
        let obj_key =
            DirectHandle::<objects::Object, Handle<objects::Object>>::with_object_object(keys.get(i), isolate);
        let key = <DirectHandle<Symbol>>::with_object(
            cast::<Symbol, objects::Object, _, Tagged<Symbol>>(obj_key.deref_object()),
            isolate,
        );
        check!(key.is_any_private_name(), c"key->is_any_private_name()");
        let mut value = DirectHandle::<objects::Object, Handle<objects::Object>>::new();
        if !objects::Object::get_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(receiver),
            DirectHandle::from_direct_handle_symbol(key),
        )
        .to_direct_handle(value.p())
        {
            return false;
        }
        if key.is_private_brand() {
            if include_methods_or_accessors {
                rt::dcheck!(is_context(value.deref_object()));
                let value_context = <DirectHandle<contexts::Context>>::with_object(
                    cast::<contexts::Context, objects::Object, _, Tagged<contexts::Context>>(value.deref_object()),
                    isolate,
                );
                rt::object!(t = function::construct(var_mode_filter));
                rt::scoped!(function_2<u8>, t_2 = rt::function!(instance_filter(_)));
                rt::object!(function_41, t_3 = function_41::construct::<GetPrivateMembersClosure_2>(add_private_entry));
                for_each_context_local(isolate, value_context, t, t_2.p(), t_3);
            }
        } else if include_fields {
            // Private fields
            let name = <DirectHandle<string::String>>::with_object(
                cast::<string::String, Union<string::String, Undefined>, _, Tagged<string::String>>(
                    cast::<Symbol, Symbol, _, Tagged<Symbol>>(key.deref()).description(),
                ),
                isolate,
            );
            names_out.push_back(Local::<Value>::from_local(Utils::to_local_string(name)));
            values_out.push_back(Utils::to_local_object(value));
        }
    }
    // DCHECK_EQ(names_out->size(), values_out->size());
    // DCHECK_LE(names_out->size(), private_entries_count);
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPrivateMembersClosure {
    pub private_entries_count: Ptr<i32>,
}

impl GetPrivateMembersClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        mode: VariableMode,
        p2: DirectHandle<string::String>,
        p3: DirectHandle<objects::Object, Handle<objects::Object>>,
    ) {
        *self.private_entries_count.m() = (*self.private_entries_count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPrivateMembersClosure_2 {
    pub names_out: Ptr<Ptr<LocalVector<Value>>>,
    pub values_out: Ptr<Ptr<LocalVector<Value>>>,
}

impl GetPrivateMembersClosure_2 {
    #[inline]
    pub unsafe fn call(
        &self,
        mode: VariableMode,
        name: DirectHandle<string::String>,
        value: DirectHandle<objects::Object, Handle<objects::Object>>,
    ) {
        rt::dcheck!(!matches!(mode, VariableMode::PrivateMethod) || is_js_function(value.deref_object()));
        rt::dcheck!(!!matches!(mode, VariableMode::PrivateMethod) || is_accessor_pair(value.deref_object()));
        (*self.names_out).push_back(Local::<Value>::from_local(Utils::to_local_string(name)));
        (*self.values_out).push_back(Utils::to_local_object(value));
    }
}

/// Forwards to v8::Object::CreationContext, but with special handling for
/// JSGlobalProxy objects.
pub unsafe fn get_creation_context(value: Local<Object>) -> MaybeLocal<Context> {
    if is_js_global_proxy_heap_object(Utils::open_direct_handle_object(value.deref()).deref().base) {
        return MaybeLocal::new();
    }
    value.get_creation_context()
}

/// Defines if VM will pause on exceptions or not.
/// If BreakOnAnyExceptions is set then VM will pause on caught and uncaught
/// exception, if BreakOnUncaughtException is set then VM will pause only on
/// uncaught exception, otherwise VM won't stop on any exception.
pub unsafe fn change_break_on_exception(isolate: Ptr<v8_isolate::Isolate>, type_: ExceptionBreakState) {
    let i_isolate = isolate.cast::<Isolate>();
    i_isolate.debug().change_break_on_exception(
        ExceptionBreakType::BreakCaughtException,
        matches!(type_, ExceptionBreakState::BreakOnCaughtException | ExceptionBreakState::BreakOnAnyException),
    );
    i_isolate.debug().change_break_on_exception(
        ExceptionBreakType::BreakUncaughtException,
        matches!(type_, ExceptionBreakState::BreakOnUncaughtException | ExceptionBreakState::BreakOnAnyException),
    );
}

pub unsafe fn set_break_points_active(v8_isolate: Ptr<v8_isolate::Isolate>, is_active: bool) {
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    isolate.debug().set_break_points_active(is_active);
}

pub unsafe fn prepare_step(v8_isolate: Ptr<v8_isolate::Isolate>, action: StepAction, enter_functions: bool) {
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8BasicScope::new(isolate));
    check!(isolate.debug().check_execution_state(), c"isolate->debug()->CheckExecutionState()");
    // Clear all current stepping setup.
    isolate.debug().clear_stepping();
    // Prepare step.
    isolate.debug().set_step_over_enters_functions(matches!(action, StepAction::StepOver) && enter_functions);
    isolate.debug().prepare_step(debug::StepAction::from_raw(action as i8));
}

pub unsafe fn prepare_restart_frame(v8_isolate: Ptr<v8_isolate::Isolate>, call_frame_ordinal: i32) -> bool {
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8BasicScope::new(isolate));
    check!(isolate.debug().check_execution_state(), c"isolate->debug()->CheckExecutionState()");
    rt::object!(it = DebugStackTraceIterator::construct(isolate, call_frame_ordinal));
    if it.done() || !it.can_be_restarted() {
        return false;
    }
    // Clear all current stepping setup.
    isolate.debug().clear_stepping();
    isolate.debug().set_step_over_enters_functions(false);
    it.prepare_restart();
    true
}

pub unsafe fn clear_stepping(v8_isolate: Ptr<v8_isolate::Isolate>) {
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    // Clear all current stepping setup.
    isolate.debug().clear_stepping();
    isolate.debug().set_step_over_enters_functions(false);
}

pub unsafe fn break_right_now(v8_isolate: Ptr<v8_isolate::Isolate>, break_reasons: BreakReasons) -> bool {
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8BasicScope::new(isolate));
    let delivered = isolate.debug().handle_debug_break(IgnoreBreakMode::IgnoreIfAllFramesBlackboxed, break_reasons);
    if isolate.debug().is_restart_frame_scheduled() {
        isolate.terminate_execution();
    }
    delivered
}

pub unsafe fn set_terminate_on_resume(v8_isolate: Ptr<v8_isolate::Isolate>) {
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    isolate.debug().set_terminate_on_resume();
}

pub unsafe fn can_break_program(v8_isolate: Ptr<v8_isolate::Isolate>) -> bool {
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8BasicScope::new(isolate));
    !isolate.debug().all_frames_on_stack_are_blackboxed()
}

impl ScriptSource {
    /// The number of characters in case of JavaScript or
    /// the size of the memory in case of WebAssembly.
    pub unsafe fn length(&self) -> usize {
        let source = Utils::open_direct_handle_script_source(self.p());
        if is_string_heap_object(source.deref_heap_object()) {
            return cast::<string::String, HeapObject, _, DirectHandle<string::String>>(source).length() as usize;
        }
        self.size()
    }

    /// The actual size of the source in bytes.
    pub unsafe fn size(&self) -> usize {
        let source = Utils::open_direct_handle_script_source(self.p());
        if is::<
            HeapObject,
            _,
            CastTraitsImpl<CppGCManaged<NativeModule>>,
            CastTraitsCppGCManagedBase,
            (),
            _,
            CastTraitsCppGCManagedBase,
            (),
            _,
            _,
            _,
            _,
        >(source.deref_heap_object())
        {
            return Ptr::to(
                &mut rt::scoped(
                    cast::<CppGCManaged<NativeModule>, HeapObject, _, Tagged<CppGCManaged<NativeModule>>>(
                        source.deref_heap_object(),
                    )
                    .ptr::<{ TypeIdForManaged::<NativeModule>::VALUE as u32 }>(),
                )
                .0,
            )
            .arrow_mut()
            .wire_bytes()
            .size();
        }
        if !is_string_heap_object(source.deref_heap_object()) {
            return 0;
        }
        let string = cast::<string::String, HeapObject, _, DirectHandle<string::String>>(source);
        string.length().wrapping_mul(if string.is_two_byte_representation() { 2i32 } else { 1i32 } as u32) as usize
    }

    pub unsafe fn java_script_code(&self) -> MaybeLocal<String> {
        let source = Utils::open_direct_handle_script_source(self.p());
        if !is_string_heap_object(source.deref_heap_object()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_string(cast::<string::String, HeapObject, _, _>(source)))
    }

    /// When the size is exceeded, returns `just` of an empty vector.
    pub unsafe fn get_wasm_bytecode(&self, ret: Ptr<Maybe<vector<u8, allocator<u8>>>>, max_size: usize) {
        let source = Utils::open_direct_handle_script_source(self.p());
        if !is::<
            HeapObject,
            _,
            CastTraitsImpl<CppGCManaged<NativeModule>>,
            CastTraitsCppGCManagedBase,
            (),
            _,
            CastTraitsCppGCManagedBase,
            (),
            _,
            _,
            _,
            _,
        >(source.deref_heap_object())
        {
            *ret.m() = Maybe::new();
            return;
        }
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            ptr = cast::<CppGCManaged<NativeModule>, HeapObject, _, Tagged<CppGCManaged<NativeModule>>>(
                source.deref_heap_object()
            )
            .ptr::<{ TypeIdForManaged::<NativeModule>::VALUE as u32 }>()
        );
        let wire_bytes = ptr.arrow_mut().wire_bytes();
        if wire_bytes.size() > max_size {
            just_5(ret, Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0));
            return;
        }
        just_5(ret, Ptr::to(&mut rt::scoped(vector::with_first_first(wire_bytes.begin(), wire_bytes.end())).0));
    }
}

impl Script {
    pub unsafe fn origin_options(&self) -> ScriptOriginOptions {
        Utils::open_direct_handle_script_2(self.p()).origin_options()
    }

    pub unsafe fn was_compiled(&self) -> bool {
        matches!(Utils::open_direct_handle_script_2(self.p()).compilation_state(), ScriptCompilationState::Compiled)
    }

    /// Whether the script was baked into the startup snapshot by the
    /// StartupSerializer. Intentionally preserved through the code cache.
    pub unsafe fn is_embedded(&self) -> bool { Utils::open_direct_handle_script_2(self.p()).is_embedded() }

    pub unsafe fn id(&self) -> i32 { Utils::open_direct_handle_script_2(self.p()).id() }

    pub unsafe fn start_line(&self) -> i32 { Utils::open_direct_handle_script_2(self.p()).line_offset() }

    pub unsafe fn start_column(&self) -> i32 { Utils::open_direct_handle_script_2(self.p()).column_offset() }

    pub unsafe fn end_line(&self) -> i32 {
        let script = Utils::open_direct_handle_script_2(self.p());
        if matches!(script.type_(), ScriptType::Wasm) {
            return 0;
        }
        if !is_string_heap_object(script.source().base) {
            return script.line_offset();
        }
        let isolate = Isolate::Current();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut info = ScriptPositionInfo::new();
        script::Script::get_position_info_script(
            script,
            cast::<string::String, Union<string::String, Undefined>, _, Tagged<string::String>>(script.source())
                .length() as i32,
            info.p(),
            OffsetFlag::WithOffset,
        );
        info.line
    }

    pub unsafe fn end_column(&self) -> i32 {
        let script = Utils::open_direct_handle_script_2(self.p());
        if matches!(script.type_(), ScriptType::Wasm) {
            return Ptr::to(&mut rt::scoped(script.wasm_native_module()).0).arrow_mut().wire_bytes().length();
        }
        if !is_string_heap_object(script.source().base) {
            return script.column_offset();
        }
        let isolate = Isolate::Current();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut info = ScriptPositionInfo::new();
        script::Script::get_position_info_script(
            script,
            cast::<string::String, Union<string::String, Undefined>, _, Tagged<string::String>>(script.source())
                .length() as i32,
            info.p(),
            OffsetFlag::WithOffset,
        );
        info.column
    }

    pub unsafe fn name(&self) -> MaybeLocal<String> {
        let script = Utils::open_direct_handle_script_2(self.p());
        let isolate = Isolate::Current();
        let value =
            DirectHandle::<objects::Object, Handle<objects::Object>>::with_object_object(script.name(), isolate);
        if !is_string(value.deref_object()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_string(cast::<string::String, objects::Object, _, _>(value)))
    }

    pub unsafe fn source_url(&self) -> MaybeLocal<String> {
        let script = Utils::open_direct_handle_script_2(self.p());
        let isolate = Isolate::Current();
        let value = <DirectHandle<PrimitiveHeapObject>>::with_object(
            <Tagged<PrimitiveHeapObject>>::from_tagged_union(script.source_url()),
            isolate,
        );
        if !is_string_heap_object(value.deref().base) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_string(cast::<string::String, PrimitiveHeapObject, _, _>(value)))
    }

    pub unsafe fn source_mapping_url(&self) -> MaybeLocal<String> {
        let script = Utils::open_direct_handle_script_2(self.p());
        let isolate = Isolate::Current();
        let value = DirectHandle::<objects::Object, Handle<objects::Object>>::with_object_object(
            script.source_mapping_url(),
            isolate,
        );
        if !is_string(value.deref_object()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_string(cast::<string::String, objects::Object, _, _>(value)))
    }

    pub unsafe fn debug_id(&self) -> MaybeLocal<String> {
        let script = Utils::open_direct_handle_script_2(self.p());
        let isolate = Isolate::Current();
        let value = DirectHandle::<objects::Object, Handle<objects::Object>>::with_object_object(
            TaggedObject::from_tagged_impl(script.debug_id().base.base),
            isolate,
        );
        if !is_string(value.deref_object()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_string(cast::<string::String, objects::Object, _, _>(value)))
    }

    pub unsafe fn get_sha256_hash(&self) -> MaybeLocal<String> {
        let script = Utils::open_direct_handle_script_2(self.p());
        let isolate = Isolate::Current();
        let value = script::Script::get_script_hash(isolate, script, /* forceForInspector: */ true);
        MaybeLocal::from_local(Utils::to_local_string(value))
    }

    pub unsafe fn source(&self) -> Local<ScriptSource> {
        let script = Utils::open_direct_handle_script_2(self.p());
        let isolate = Isolate::Current();
        if matches!(script.type_(), ScriptType::Wasm) {
            let wasm_native_module = DirectHandle::<objects::Object, Handle<objects::Object>>::with_object_object(
                script.wasm_managed_native_module(),
                isolate,
            );
            return Utils::convert_object::<ScriptSource>(wasm_native_module);
        }
        let source = <DirectHandle<PrimitiveHeapObject>>::with_object(
            <Tagged<PrimitiveHeapObject>>::from_tagged_union(script.source()),
            isolate,
        );
        Utils::convert::<_, ScriptSource>(source)
    }

    pub unsafe fn is_wasm(&self) -> bool {
        matches!(Utils::open_direct_handle_script_2(self.p()).type_(), ScriptType::Wasm)
    }

    pub unsafe fn is_module(&self) -> bool { Utils::open_direct_handle_script_2(self.p()).origin_options().is_module() }
}

pub unsafe fn get_smi_value(array: DirectHandle<FixedArray>, index: i32) -> i32 { Smi::to_int(array.get(index as u32)) }

pub unsafe fn compare_break_location(loc1: Ptr<BreakLocation>, loc2: Ptr<BreakLocation>) -> bool {
    loc1.position() < loc2.position()
}

pub unsafe fn compare_break_location_plain(p0: *const BreakLocation, p1: *const BreakLocation) -> bool {
    compare_break_location(Ptr::new(p0), Ptr::new(p1))
}

impl Script {
    pub unsafe fn get_possible_breakpoints(
        &self,
        start: Ptr<Location>,
        end: Ptr<Location>,
        restrict_to_function: bool,
        locations: Ptr<vector<interface_types::BreakLocation, allocator<interface_types::BreakLocation>>>,
    ) -> bool {
        check!(!start.is_empty(), c"!start.IsEmpty()");
        let script = Utils::open_handle_script_2(self.p());
        if matches!(script.type_(), ScriptType::Wasm) {
            rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
            return wasm_objects::WasmScript::get_possible_breakpoints(native_module.raw(), start, end, locations);
        }
        let isolate = Isolate::Current();
        let mut start_offset: i32 = 0;
        let mut end_offset: i32 = 0;
        if !self.get_source_offset(start, GetSourceOffsetMode::Clamp).to(start_offset.p()) {
            return false;
        }
        if end.is_empty() {
            end_offset = i32::MAX;
        } else if !self.get_source_offset(end, GetSourceOffsetMode::Clamp).to(end_offset.p()) {
            return false;
        }
        if start_offset >= end_offset {
            return true;
        }
        rt::scoped!(vector<BreakLocation, allocator<BreakLocation>>, v8_locations = vector::<BreakLocation, allocator<BreakLocation>>::new());
        if !isolate.debug().get_possible_breakpoints(
            script,
            start_offset,
            end_offset,
            restrict_to_function,
            v8_locations.p(),
        ) {
            return false;
        }
        sort_with_comp::<
            _,
            Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>,
            Ptr<BreakLocation>,
            _,
            _,
            __unwrap_iter_impl<__wrap_iter<Ptr<BreakLocation>>>,
        >(v8_locations.begin_mut(), v8_locations.end_mut(), Some(compare_break_location_plain));
        for v8_location in rt::each(v8_locations.begin_mut().__i, v8_locations.end_mut().__i) {
            let location = self.get_source_location(v8_location.position());
            locations.emplace_back_break_location_type(
                location.get_line_number(),
                location.get_column_number(),
                v8_location.type_(),
            );
        }
        true
    }

    pub unsafe fn get_source_offset(&self, location: Ptr<Location>, mode: GetSourceOffsetMode) -> Maybe<i32> {
        let script = Utils::open_direct_handle_script_2(self.p());
        if matches!(script.type_(), ScriptType::Wasm) {
            return if location.get_line_number() == 0 { just(location.get_column_number()) } else { nothing::<i32>() };
        }
        let mut line = location.get_line_number();
        let mut column = location.get_column_number();
        if !script.has_source_url_comment() {
            // Line/column number for inline <script>s with sourceURL annotation
            // are supposed to be related to the <script> tag, otherwise they
            // are relative to the parent file. Keep this in sync with the logic
            // in get_source_location() below.
            line = line.wrapping_sub(script.line_offset());
            if line == 0 {
                column = column.wrapping_sub(script.column_offset());
            }
        }
        let isolate = Isolate::Current();
        script::Script::init_line_ends(isolate, script);
        let line_ends =
            cast::<FixedArray, Union<Smi, FixedArray>, _, DirectHandle<FixedArray>>(direct_handle_tagged::<
                Union<Smi, FixedArray>,
                _,
                Handle<Union<Smi, FixedArray>>,
            >(
                script.line_ends(), isolate
            ));
        if line < 0 {
            if matches!(mode, GetSourceOffsetMode::Clamp) {
                return just(0);
            }
            return Maybe::<i32>::new_i32();
        }
        let lines_end_len = *Ptr::to(&mut line_ends.ulength()).value_move();
        if line as u32 >= lines_end_len {
            if matches!(mode, GetSourceOffsetMode::Clamp) {
                rt::dcheck!(lines_end_len > 0);
                return just(get_smi_value(line_ends, lines_end_len.wrapping_sub(1) as i32));
            }
            return Maybe::<i32>::new_i32();
        }
        if column < 0 {
            if !matches!(mode, GetSourceOffsetMode::Clamp) {
                return Maybe::<i32>::new_i32();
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
            rt::dcheck!(lines_end_len > 0);
            if (line as u32) < lines_end_len - 1 || matches!(mode, GetSourceOffsetMode::Clamp) {
                return just_copy(line_end_offset);
            }
            return Maybe::<i32>::new_i32();
        }
        just_copy(offset)
    }

    pub unsafe fn get_source_location(&self, offset: i32) -> Location {
        let script = Utils::open_direct_handle_script_2(self.p());
        let mut info = ScriptPositionInfo::new();
        script::Script::get_position_info_script(script, offset, info.p(), OffsetFlag::WithOffset);
        if script.has_source_url_comment() {
            // Line/column number for inline <script>s with sourceURL annotation
            // are supposed to be related to the <script> tag, otherwise they
            // are relative to the parent file. Keep this in sync with the logic
            // in get_source_offset() above.
            info.line = info.line.wrapping_sub(script.line_offset());
            if info.line == 0 {
                info.column = info.column.wrapping_sub(script.column_offset());
            }
        }
        rt::local!(v = Location::construct_with_line_number(info.line, info.column));
        *v
    }

    pub unsafe fn set_breakpoint(&self, condition: Local<String>, location: Ptr<Location>, id: Ptr<i32>) -> bool {
        let script = Utils::open_handle_script_2(self.p());
        let isolate = Isolate::Current();
        let mut offset: i32 = 0;
        if !self.get_source_offset(location, GetSourceOffsetMode::Strict).to(offset.p()) {
            return false;
        }
        if !isolate.debug().set_break_point_for_script(
            script,
            Utils::open_direct_handle_string(condition.deref()),
            offset.p(),
            id,
        ) {
            return false;
        }
        location.assign_move(Ptr::to(&mut self.get_source_location(offset)));
        true
    }

    pub unsafe fn set_instrumentation_breakpoint(&self, id: Ptr<i32>) -> bool {
        let script = Utils::open_direct_handle_script_2(self.p());
        let isolate = Isolate::Current();
        if matches!(script.type_(), ScriptType::Wasm) {
            isolate.debug().set_instrumentation_breakpoint_for_wasm_script(script, id);
            return true;
        }
        rt::local!(it = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script.deref()));
        let mut sfi = it.next();
        while !sfi.base.is_null() {
            // Node.js compiles CJS modules via ScriptCompiler::compile_function so that
            // module-local bindings like __filename can be injected as function
            // parameters without leaking into the global scope. The resulting Script
            // carries two SFIs: a synthetic toplevel that just returns the wrapped
            // function, and the wrapped SFI that the embedder actually invokes. For
            // such scripts we should pick the wrapped SFI.
            if if script.is_wrapped() { sfi.is_wrapped() } else { sfi.is_toplevel() } {
                return isolate.debug().set_breakpoint_for_function(
                    handle(sfi, isolate),
                    DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()),
                    id,
                    BreakPointKind::Instrumentation,
                );
            }
            sfi = it.next();
        }
        false
    }

    pub unsafe fn remove_wasm_breakpoint(&self, id: i32) {
        let script = Utils::open_direct_handle_script_2(self.p());
        let isolate = Isolate::Current();
        isolate.debug().remove_breakpoint_for_wasm_script(script, id);
    }
}

pub unsafe fn remove_breakpoint(v8_isolate: Ptr<v8_isolate::Isolate>, id: i32) {
    let isolate = v8_isolate.cast::<Isolate>();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    isolate.debug().remove_breakpoint(id);
}

pub unsafe fn get_current_platform() -> Ptr<Platform> { V8::get_current_platform() }

pub unsafe fn force_garbage_collection(isolate: Ptr<v8_isolate::Isolate>, embedder_stack_state: EmbedderStackState) {
    rt::object!(
        stack_scope = EmbedderStackStateScope::construct(
            isolate.cast::<Isolate>().heap_mut(),
            EmbedderStackStateOrigin::ImplicitThroughTask,
            embedder_stack_state
        )
    );
    isolate.low_memory_notification();
}

impl WasmScript {
    pub unsafe fn cast(script: Ptr<Script>) -> Ptr<Self> {
        check!(script.is_wasm(), c"script->IsWasm()");
        script.cast()
    }
}

pub unsafe fn get_debug_symbol_type(type_: WasmDebugSymbolsType) -> Maybe<DebugSymbolsType> {
    match type_ {
        WasmDebugSymbolsType::EmbeddedDWARF => just(DebugSymbolsType::EmbeddedDWARF),
        WasmDebugSymbolsType::ExternalDWARF => just(DebugSymbolsType::ExternalDWARF),
        WasmDebugSymbolsType::SourceMap => just(DebugSymbolsType::SourceMap),
        WasmDebugSymbolsType::None_ => Maybe::<DebugSymbolsType>::new_debug_symbols_type(),
    }
}

impl WasmScript {
    pub unsafe fn get_debug_symbols(
        &self,
        ret: Ptr<vector<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>>>,
    ) {
        let script = Utils::open_direct_handle_script_2(self.p().cast());
        // DCHECK_EQ(i::Script::Type::Wasm, script->type());
        *ret.m() = vector::new();
        let _debug_symbols = rt::guard(ret);
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
        let symbols = native_module.arrow_mut().module().debug_symbols;
        let mut i: usize = 0;
        while i < symbols.size_2() {
            'next: {
                let symbol = symbols.index_mut(i);
                let type_ = get_debug_symbol_type(symbol.type_);
                if type_.is_nothing() {
                    break 'next;
                }
                let wire_bytes = ModuleWireBytes::new(native_module.arrow_mut().wire_bytes());
                let external_url = wire_bytes.get_name_or_null(symbol.external_url);
                ret.push_back(Ptr::to(&mut WasmScriptDebugSymbols {
                    type_: type_.from_just(),
                    external_url: span::from_value(external_url),
                }));
            }
            i += 1;
        }
        core::mem::forget(_debug_symbols);
    }

    pub unsafe fn num_functions(&self) -> i32 {
        let script = Utils::open_direct_handle_script_2(self.p().cast());
        // DCHECK_EQ(i::Script::Type::Wasm, script->type());
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
        let module = native_module.arrow_mut().module();
        // DCHECK_GE(i::MAX_INT, module->functions.size());
        module.functions.size() as i32
    }

    pub unsafe fn num_imported_functions(&self) -> i32 {
        let script = Utils::open_direct_handle_script_2(self.p().cast());
        // DCHECK_EQ(i::Script::Type::Wasm, script->type());
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
        let module = native_module.arrow_mut().module();
        rt::dcheck!(MAX_INT as u32 >= module.num_imported_functions);
        module.num_imported_functions as i32
    }

    pub unsafe fn get_function_range(&self, function_index: i32) -> pair<i32, i32> {
        let script = Utils::open_direct_handle_script_2(self.p().cast());
        // DCHECK_EQ(i::Script::Type::Wasm, script->type());
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
        let module = native_module.arrow_mut().module();
        rt::dcheck!(0 <= function_index);
        // DCHECK_GT(module->functions.size(), function_index);
        let func = module.functions.index(function_index as usize);
        rt::dcheck!(MAX_INT as u32 >= func.code.offset());
        rt::dcheck!(MAX_INT as u32 >= func.code.end_offset());
        make_pair::<i32, i32, _, _, _, _>(func.code.offset() as i32, func.code.end_offset() as i32)
    }

    pub unsafe fn get_containing_function(&self, byte_offset: i32) -> i32 {
        let script = Utils::open_direct_handle_script_2(self.p().cast());
        // DCHECK_EQ(i::Script::Type::Wasm, script->type());
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
        let module = native_module.arrow_mut().module();
        rt::dcheck!(0 <= byte_offset);
        get_containing_wasm_function(module, byte_offset as u32)
    }

    pub unsafe fn disassemble(
        &self,
        collector: Ptr<DisassemblyCollector>,
        function_body_offsets: Ptr<vector<i32, allocator<i32>>>,
    ) {
        let script = Utils::open_direct_handle_script_2(self.p().cast());
        // DCHECK_EQ(i::Script::Type::Wasm, script->type());
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
        let module = native_module.arrow_mut().module();
        let wire_bytes = ModuleWireBytes::new(native_module.arrow_mut().wire_bytes());
        disassemble_wasm_module(
            module,
            wire_bytes,
            native_module.arrow_mut().get_names_provider(),
            collector,
            function_body_offsets,
        );
    }
}

/// "Static" version of WasmScript::disassemble, for use with cached scripts
/// where we only have raw wire bytes available.
pub unsafe fn disassemble(
    wire_bytes: Vector<u8>,
    collector: Ptr<DisassemblyCollector>,
    function_body_offsets: Ptr<vector<i32, allocator<i32>>>,
) {
    wasm_disassembler::disassemble(wire_bytes, collector, function_body_offsets);
}

impl WasmScript {
    pub unsafe fn get_function_hash(&self, function_index: i32) -> u32 {
        let script = Utils::open_direct_handle_script_2(self.p().cast());
        // DCHECK_EQ(i::Script::Type::Wasm, script->type());
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
        let module = native_module.arrow_mut().module();
        rt::dcheck!(0 <= function_index);
        // DCHECK_GT(module->functions.size(), function_index);
        let func = module.functions.index(function_index as usize);
        let wire_bytes = ModuleWireBytes::new(native_module.arrow_mut().wire_bytes());
        let function_bytes = wire_bytes.get_function_bytes(func);
        // TODO(herhut): Maybe also take module, name and signature into account.
        StringHasher::hash_sequential_string(
            function_bytes.begin(),
            function_bytes.length() as u32,
            HashSeed::default(),
            Ptr::null(),
        )
    }

    pub unsafe fn get_module_build_id(&self) -> Maybe<span<u8>> {
        let script = Utils::open_direct_handle_script_2(self.p().cast());
        // DCHECK_EQ(i::Script::Type::Wasm, script->type());
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
        let wasm_module = native_module.arrow_mut().module();
        let build_id = wasm_module.build_id.p();
        if build_id.is_empty() {
            return Maybe::new();
        }
        just(span::with_first(
            native_module.arrow_mut().wire_bytes().begin().offset((*build_id).offset() as isize),
            build_id.length() as usize,
        ))
    }

    pub unsafe fn code_offset(&self) -> i32 {
        let script = Utils::open_direct_handle_script_2(self.p().cast());
        // DCHECK_EQ(i::Script::Type::Wasm, script->type());
        rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
        let module = native_module.arrow_mut().module();
        // If the module contains at least one function, the code offset must have
        // been initialized, and it cannot be zero.
        rt::dcheck!(!(module.num_declared_functions > 0) || module.code.offset() != 0);
        module.code.offset() as i32
    }
}

impl Location {
    pub unsafe fn construct_with_line_number(&self, line_number: i32, column_number: i32) {
        self.m().line_number = line_number;
        self.m().column_number = column_number;
        self.m().is_empty = false;
    }

    /// Create empty location.
    pub unsafe fn construct(&self) {
        self.m().line_number = *LINE_OFFSET_NOT_FOUND.p();
        self.m().column_number = *LINE_OFFSET_NOT_FOUND.p();
        self.m().is_empty = true;
    }

    // DCHECK(!is_empty());
    pub unsafe fn get_line_number(&self) -> i32 { self.line_number }

    // DCHECK(!is_empty());
    pub unsafe fn get_column_number(&self) -> i32 { self.column_number }

    pub unsafe fn is_empty(&self) -> bool { self.is_empty }
}

pub unsafe fn get_loaded_scripts(mut v8_isolate: Ptr<v8_isolate::Isolate>, scripts: Ptr<VectorScriptGlobal>) {
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    rt::local!(iterator = ScriptIterator::construct(isolate));
    let mut script = iterator.next();
    while !script.base.is_null() {
        'next: {
            if !matches!(script.type_(), ScriptType::Normal) && !matches!(script.type_(), ScriptType::Wasm) {
                break 'next;
            }
            if !script.has_valid_source() {
                break 'next;
            }
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let script_handle = <DirectHandle<script::Script>>::with_object(script, isolate);
            scripts.emplace_back_with_2_args_2(
                v8_isolate.p(),
                Ptr::to(&mut to_api_handle::<Script>(DirectHandle::from_direct_handle_script(script_handle))),
            );
        }
        script = iterator.next();
    }
}

pub unsafe fn get_context_scripts(v8_isolate: Ptr<v8_isolate::Isolate>, context_scripts: Ptr<MapI32UnorderedSet>) {
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    isolate.debug().get_context_scripts(context_scripts);
}

pub unsafe fn get_script_origin(v8_isolate: Ptr<v8_isolate::Isolate>, script_id: i32) -> OptionalScriptOrigin {
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    {
        rt::local!(iterator = ScriptIterator::construct(isolate));
        let mut script = iterator.next();
        while !script.base.is_null() {
            if script.id() == script_id {
                let script_name = DirectHandle::<objects::Object, Handle<objects::Object>>::with_object_object(
                    script.get_name_or_source_url(),
                    isolate,
                );
                let source_map_url = DirectHandle::<objects::Object, Handle<objects::Object>>::with_object_object(
                    script.source_mapping_url(),
                    isolate,
                );
                let host_defined_options = DirectHandle::<objects::Object, Handle<objects::Object>>::with_object_object(
                    TaggedObject::from_tagged_impl(script.host_defined_options().base.base),
                    isolate,
                );
                let options = script.origin_options();
                let is_wasm = matches!(script.type_(), ScriptType::Wasm);
                rt::local!(
                    origin = ScriptOrigin::construct(
                        Utils::to_local_object(script_name),
                        script.line_offset(),
                        script.column_offset(),
                        options.is_shared_cross_origin(),
                        script.id(),
                        Utils::to_local_object(source_map_url),
                        options.is_opaque(),
                        is_wasm,
                        options.is_module(),
                        Local::<Data>::from_local_value(Utils::to_local_object(host_defined_options))
                    )
                );
                return OptionalScriptOrigin::from_value_2(origin);
            }
            script = iterator.next();
        }
    }
    OptionalScriptOrigin::from_nullopt_t(NULLOPT)
}

pub unsafe fn compile_inspector_script(
    v8_isolate: Ptr<v8_isolate::Isolate>,
    source: Local<String>,
) -> MaybeLocal<UnboundScript> {
    let isolate = v8_isolate.cast::<Isolate>();
    let context = Utils::to_local::<NativeContext, _, Context>(isolate.native_context());
    rt::object!(api_scope = PrepareForDebugInterfaceExecutionScope::construct(isolate, context));
    let str_ = Utils::open_handle_ptr(source.deref());
    let mut result = <DirectHandle<SharedFunctionInfo>>::new();
    let cached_data: Ptr<AlignedCachedData> = Ptr::null();
    let mut compilation_details = CompilationDetails::new();
    let maybe_function_info = Compiler::get_shared_function_info_for_script_with_cached_data(
        isolate,
        str_,
        Ptr::to(&mut ScriptDetails::new()),
        cached_data,
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheBecauseInspector,
        if V8_FLAGS.expose_inspector_scripts.to_value() {
            NativesFlag::NOT_NATIVES_CODE
        } else {
            NativesFlag::INSPECTOR_CODE
        },
        compilation_details.p(),
    );
    let has_exception = !maybe_function_info.to_handle(result.p());
    if has_exception {
        return MaybeLocal::new();
    }
    MaybeLocal::from_local(
        api_scope.escape(to_api_handle(DirectHandle::from_direct_handle_shared_function_info(result))),
    )
}

pub unsafe fn enter_debugging_for_isolate(v8_isolate: Ptr<v8_isolate::Isolate>) {
    let isolate = v8_isolate.cast::<Isolate>();
    get_wasm_engine().enter_debugging_for_isolate(isolate);
}

pub unsafe fn leave_debugging_for_isolate(v8_isolate: Ptr<v8_isolate::Isolate>) {
    let isolate = v8_isolate.cast::<Isolate>();
    get_wasm_engine().leave_debugging_for_isolate(isolate);
}

pub unsafe fn set_debug_delegate(v8_isolate: Ptr<v8_isolate::Isolate>, delegate: Ptr<DebugDelegate>) {
    let isolate = v8_isolate.cast::<Isolate>();
    if !delegate.is_null() {
        Utils::api_check(
            !isolate.serializer_enabled(),
            c"v8::debug::SetDebugDelegate".p(),
            c"Cannot set debug delegate while creating a snapshot".p(),
        );
    }
    isolate.debug().set_debug_delegate(delegate);
}

pub unsafe fn set_async_event_delegate(v8_isolate: Ptr<v8_isolate::Isolate>, delegate: Ptr<AsyncEventDelegate>) {
    v8_isolate.cast::<Isolate>().set_async_event_delegate(delegate);
}

pub unsafe fn reset_blackboxed_state_cache(v8_isolate: Ptr<v8_isolate::Isolate>, script: Local<Script>) {
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    rt::local!(
        iter = SharedFunctionInfoScriptIterator::construct_with_isolate(
            isolate,
            Utils::open_direct_handle_script_2(script.deref()).deref()
        )
    );
    let mut info = iter.next();
    while !info.base.is_null() {
        let debug_info = isolate.debug().try_get_debug_info(info);
        if debug_info.to_bool() {
            debug_info.value_mut().set_computed_debug_is_blackboxed(false);
        }
        info = iter.next();
    }
}

pub unsafe fn estimated_value_size(v8_isolate: Ptr<v8_isolate::Isolate>, value: Local<Value>) -> i32 {
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    let object = Utils::open_direct_handle_data(value.deref().cast());
    if is_smi_object(object.deref_object()) {
        return TAGGED_SIZE;
    }
    check!(is_heap_object(object.deref_object()), c"IsHeapObject(*object)");
    cast::<HeapObject, objects::Object, _, DirectHandle<HeapObject>>(object).size()
}

impl AccessorPair {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast());
        Utils::api_check(
            is_accessor_pair(obj.deref_object()),
            c"v8::debug::AccessorPair::Cast".p(),
            c"Value is not a v8::debug::AccessorPair".p(),
        );
    }
}

impl WasmValueObject {
    pub unsafe fn check_cast(that: Ptr<Value>) {
        let obj = Utils::open_direct_handle_data(that.cast());
        Utils::api_check(
            is_wasm_value_object(obj.deref_object()),
            c"v8::debug::WasmValueObject::Cast".p(),
            c"Value is not a v8::debug::WasmValueObject".p(),
        );
    }

    pub unsafe fn is_wasm_value_object(that: Local<Value>) -> bool {
        let obj = Utils::open_direct_handle_data(that.deref().cast());
        is_wasm_value_object(obj.deref_object())
    }

    pub unsafe fn type_(&self) -> Local<String> {
        let object = cast::<
            debug_wasm_objects::WasmValueObject,
            JSReceiver,
            _,
            DirectHandle<debug_wasm_objects::WasmValueObject>,
        >(Utils::open_direct_handle_object(self.p().cast()));
        let isolate = Isolate::Current();
        let type_ = <DirectHandle<string::String>>::with_object(object.type_(), isolate);
        Utils::to_local_string(type_)
    }
}

pub unsafe fn get_builtin(v8_isolate: Ptr<v8_isolate::Isolate>, requested_builtin: Builtin) -> Local<Function> {
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    rt::scoped!(HandleScope, handle_scope = HandleScope::new(isolate));
    let _cmp = matches!(requested_builtin, Builtin::StringToLowerCase);
    rt::check!(_cmp, v8_fatal, c"requested_builtin == kStringToLowerCase");
    let builtin = builtin::StringPrototypeToLocaleLowerCase;
    let factory = isolate.factory();
    let name = <DirectHandle<string::String>>::from_handle_internalized_string(isolate.factory().empty_string());
    let context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
    let info = <DirectHandle<SharedFunctionInfo>>::from_handle(factory.new_shared_function_info_for_builtin(
        MaybeDirectHandle::from_direct_handle(name),
        builtin,
        0,
        ADAPT,
        FunctionKind::NormalFunction,
    ));
    info.set_language_mode(LanguageMode::Strict);
    let fun: Handle_2<JSFunction> = {
        rt::local!(
            t = JSFunctionBuilder::construct(isolate, info, DirectHandle::from_direct_handle_native_context(context))
        );
        t.set_map(DirectHandle::from_handle(isolate.function_without_prototype_map())).build()
    };
    Utils::to_local::<JSFunction, _, Function>(handle_scope.close_and_escape(fun))
}

pub unsafe fn set_console_delegate(v8_isolate: Ptr<v8_isolate::Isolate>, delegate: Ptr<ConsoleDelegate>) {
    let isolate = v8_isolate.cast::<Isolate>();
    if delegate.is_null() {
        isolate.set_console_delegate(Ptr::null());
    } else {
        isolate.set_console_delegate(delegate);
    }
}

impl ConsoleCallArguments {
    pub unsafe fn construct(&self, info: Ptr<FunctionCallbackInfo<Value>>) {
        self.m().isolate = info.get_isolate();
        self.m().values = info.address_of_first_argument();
        self.m().length = info.length();
    }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>, args: Ptr<BuiltinArguments>) {
        self.m().isolate = isolate.cast();
        self.m().values = if args.length() > 1 { args.address_of_first_argument() } else { Ptr::null() };
        self.m().length = args.length().wrapping_sub(1);
    }
}

pub unsafe fn create_message_from_exception(
    v8_isolate: Ptr<v8_isolate::Isolate>,
    v8_error: Local<Value>,
) -> Local<Message> {
    let obj = Utils::open_direct_handle_data(v8_error.deref().cast());
    let isolate = v8_isolate.cast::<Isolate>();
    let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(isolate));
    rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
    Utils::message_to_local(scope.close_and_escape(isolate.create_message_from_exception(obj)))
}

impl GeneratorObject {
    pub unsafe fn script(&self) -> MaybeLocal<Script> {
        let obj = Utils::open_direct_handle_generator_object(self.p());
        let maybe_script = TaggedObject::from_tagged_impl(obj.function().shared().script().base);
        if !is_script(maybe_script) {
            return MaybeLocal::new();
        }
        let isolate = Isolate::Current();
        let script = <DirectHandle<script::Script>>::with_object(
            cast::<script::Script, objects::Object, _, Tagged<script::Script>>(maybe_script),
            isolate,
        );
        MaybeLocal::from_local(to_api_handle::<Script>(DirectHandle::from_direct_handle_script(script)))
    }

    pub unsafe fn function(&self) -> Local<Function> {
        let obj = Utils::open_direct_handle_generator_object(self.p());
        Utils::to_local_js_function(direct_handle_tagged(obj.function(), Isolate::Current()))
    }

    pub unsafe fn suspended_location(&self) -> Location {
        let obj = Utils::open_direct_handle_generator_object(self.p());
        check!(obj.is_suspended(), c"obj->is_suspended()");
        let maybe_script = TaggedObject::from_tagged_impl(obj.function().shared().script().base);
        if !is_script(maybe_script) {
            rt::local!(v = Location::construct());
            return *v;
        }
        let isolate = Isolate::Current();
        let script = <DirectHandle<script::Script>>::with_object(
            cast::<script::Script, objects::Object, _, Tagged<script::Script>>(maybe_script),
            isolate,
        );
        let mut info = ScriptPositionInfo::new();
        SharedFunctionInfo::ensure_source_positions_available(
            isolate,
            direct_handle_tagged(obj.function().shared(), isolate),
        );
        script::Script::get_position_info_script(script, obj.source_position(), info.p(), OffsetFlag::WithOffset);
        rt::local!(v = Location::construct_with_line_number(info.line, info.column));
        *v
    }

    pub unsafe fn is_suspended(&self) -> bool { Utils::open_direct_handle_generator_object(self.p()).is_suspended() }

    pub unsafe fn cast(value: Local<Value>) -> Local<Self> {
        check!(value.is_generator_object(), c"value->IsGeneratorObject()");
        to_api_handle(Utils::open_direct_handle_data(value.deref().cast()))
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
    let self_ = Utils::open_handle_function(function.deref());
    let recv_obj = Utils::open_handle_data(recv.deref().cast());
    let arguments = args.data().cast::<DirectHandle<objects::Object, Handle<objects::Object>>>();
    // Disable breaks in side-effect free mode.
    let _disable_break_scope = rt::scoped(DisableBreak::new(isolate.debug(), throw_on_side_effect));
    if throw_on_side_effect {
        isolate.debug().start_side_effect_check_mode();
    }
    let result = Utils::to_maybe_local::<_, Value, Handle<objects::Object>>(Execution::call(
        isolate,
        DirectHandle::from_handle_js_receiver(self_),
        DirectHandle::from_handle(recv_obj),
        Vector::with_data(arguments, args.size()),
    ));
    if throw_on_side_effect {
        isolate.debug().stop_side_effect_check_mode();
    }
    api_scope.escape_maybe(result)
}

pub unsafe fn throw_side_effect_error(context: Local<Context>) {
    let isolate = Isolate::Current();
    rt::object!(api_scope = PrepareForDebugInterfaceExecutionScope::construct(isolate, context));
    let _disable_break_scope = rt::scoped(DisableBreak::new(isolate.debug(), true));
    isolate.throw(
        TaggedObject::from_tagged_impl(
            isolate.factory().new_eval_error(MessageTemplate::NoSideEffectDebugEvaluate).deref().base.base,
        ),
        Ptr::null(),
        false,
    );
}

pub unsafe fn evaluate_global(
    isolate: Ptr<v8_isolate::Isolate>,
    source: Local<String>,
    mode: EvaluateGlobalMode,
    repl: bool,
) -> MaybeLocal<Value> {
    let i_isolate = isolate.cast::<Isolate>();
    let context = Utils::to_local::<NativeContext, _, Context>(i_isolate.native_context());
    rt::object!(api_scope = PrepareForDebugInterfaceExecutionScope::construct(i_isolate, context));
    let repl_mode: REPLMode = if repl { REPLMode::Yes } else { REPLMode::No };
    let result = Utils::to_maybe_local_maybe_direct_handle::<_, Value, Handle<objects::Object>>(DebugEvaluate::global(
        i_isolate,
        Utils::open_handle_ptr(source.deref()),
        mode,
        repl_mode,
    ));
    api_scope.escape_maybe(result)
}

pub unsafe fn is_api_function_with_side_effects(value: Local<Value>) -> bool {
    if !value.is_function() {
        return false;
    }
    let function = Utils::open_direct_handle_function(value.as_function().deref());
    if !is_js_function_heap_object(function.deref().base) {
        return false;
    }
    let js_function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(function);
    if !js_function.shared().is_api_function() {
        return false;
    }
    let info = js_function.shared().api_func_data();
    info.has_side_effects()
}

pub unsafe fn is_builtin_or_api_function(function: Local<Function>) -> bool {
    if function.base.is_empty() {
        return false;
    }
    let self_ = Utils::open_direct_handle_function(function.deref());
    if !is_js_function_heap_object(self_.deref().base) {
        return false;
    }
    let js_function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(self_);
    let shared = js_function.shared();
    (shared.has_builtin_id() && shared.builtin_id() != builtin::CompileLazy) || shared.is_api_function()
}

pub unsafe fn is_builtin_or_api_function_value(value: Local<Value>) -> bool {
    if value.base.is_empty() || !value.is_function() {
        return false;
    }
    is_builtin_or_api_function(value.as_function())
}

pub unsafe fn global_lexical_scope_names(v8_context: Local<Context>, names: Ptr<VectorStringGlobal>) {
    let context = Utils::open_direct_handle_context(v8_context.deref());
    let isolate = Isolate::Current();
    let table =
        <DirectHandle<ScriptContextTable>>::with_object(context.native_context().script_context_table(), isolate);
    let len = *Ptr::to(&mut table.length(ACQUIRE_LOAD)).value_move();
    for i in 0..len {
        let script_context = <DirectHandle<contexts::Context>>::with_object(table.get(i), isolate);
        // DCHECK(script_context->is_script_context());
        let scope_info = <DirectHandle<ScopeInfo>>::with_object(script_context.scope_info(), isolate);
        let range = ScopeInfo::iterate_local_names(scope_info);
        let begin = range.begin();
        let end = range.end();
        while ne(begin, end) {
            'next: {
                let it = begin.deref();
                if ScopeInfo::variable_is_synthetic(it.name()) {
                    break 'next;
                }
                names.emplace_back_with_2_args_2(
                    Ptr::to(&mut isolate.cast()),
                    Ptr::to(&mut Utils::to_local_string(direct_handle_tagged(it.name(), isolate))),
                );
            }
            begin.inc();
        }
    }
}

pub unsafe fn set_return_value(v8_isolate: Ptr<v8_isolate::Isolate>, value: Local<Value>) {
    let isolate = v8_isolate.cast::<Isolate>();
    isolate.debug().set_return_value(Utils::open_direct_handle_data(value.deref().cast()).deref_object());
}

pub unsafe fn get_next_random_int64(v8_isolate: Ptr<v8_isolate::Isolate>) -> isize {
    v8_isolate.cast::<Isolate>().random_number_generator().next_int64()
}

pub unsafe fn get_debugging_id(function: Local<Function>) -> i32 {
    let callable = Utils::open_direct_handle_function(function.deref());
    if !is_js_function_heap_object(callable.deref().base) {
        return DebugInfo::NO_DEBUGGING_ID;
    }
    let func = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(callable);
    let id = Isolate::Current().debug().get_function_debugging_id(func);
    rt::dcheck!(DebugInfo::NO_DEBUGGING_ID != id);
    id
}

pub unsafe fn set_function_breakpoint(function: Local<Function>, condition: Local<String>, id: Ptr<i32>) -> bool {
    let callable = Utils::open_direct_handle_function(function.deref());
    if !is_js_function_heap_object(callable.deref().base) {
        return false;
    }
    let jsfunction = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(callable);
    let isolate = Isolate::Current();
    let condition_string: DirectHandle<string::String> = if condition.base.is_empty() {
        <DirectHandle<string::String>>::from_handle_internalized_string(isolate.factory().empty_string())
    } else {
        Utils::open_direct_handle_string(condition.deref())
    };
    isolate.debug().set_breakpoint_for_function(
        handle(jsfunction.shared(), isolate),
        condition_string,
        id,
        BreakPointKind::Regular,
    )
}

impl PostponeInterruptsScope {
    pub unsafe fn construct(&self, isolate: Ptr<v8_isolate::Isolate>) {
        let p = rt::operator_new(size_of::<interrupts_scope::PostponeInterruptsScope>())
            .cast::<interrupts_scope::PostponeInterruptsScope>();
        p.construct(isolate.cast(), StackGuard::API_INTERRUPT);
        self.m().scope = unique_ptr::<
            interrupts_scope::PostponeInterruptsScope,
            default_delete<interrupts_scope::PostponeInterruptsScope>,
        >::with_ptr(p);
    }

    pub unsafe fn destroy(&self) { self.scope.destroy::<(), (), (), ()>(); }
}

impl DisallowGarbageCollectionScope {
    pub unsafe fn construct(&self) { self.internal.p().cast::<DisallowGarbageCollectionInRelease>().construct(); }

    pub unsafe fn destroy(&self) { self.internal.p().cast::<DisallowGarbageCollectionInRelease>().destroy(); }
}

impl DisableBreakScope {
    pub unsafe fn construct(&self, isolate: Ptr<v8_isolate::Isolate>) {
        self.m().scope = make_unique::<_, unique_ptr<DisableBreak, default_delete<DisableBreak>>>(DisableBreak::new(
            isolate.cast::<Isolate>().debug(),
            true,
        ));
    }

    pub unsafe fn destroy(&self) { self.scope.destroy::<(), (), (), ()>(); }
}

impl SideEffectCheckScope {
    pub unsafe fn construct(&self, isolate: Ptr<v8_isolate::Isolate>) {
        self.m().isolate = isolate.cast();
        self.m().disable_break_scope = make_unique::<_, unique_ptr<DisableBreak, default_delete<DisableBreak>>>(
            DisableBreak::new(self.isolate.debug(), true),
        );
        self.isolate.debug().start_side_effect_check_mode();
    }

    pub unsafe fn destroy(&self) {
        self.isolate.debug().stop_side_effect_check_mode();
        self.disable_break_scope.destroy::<(), (), (), ()>();
    }

    pub unsafe fn is_active(isolate: Ptr<v8_isolate::Isolate>) -> bool {
        isolate.cast::<Isolate>().should_check_side_effects()
    }
}

impl CoverageBlockData {
    pub unsafe fn start_offset(&self) -> i32 { self.block.start }

    pub unsafe fn end_offset(&self) -> i32 { self.block.end }

    pub unsafe fn count(&self) -> u32 { self.block.count }
}

impl CoverageFunctionData {
    pub unsafe fn start_offset(&self) -> i32 { self.function.start }

    pub unsafe fn end_offset(&self) -> i32 { self.function.end }

    pub unsafe fn count(&self) -> u32 { self.function.count }

    pub unsafe fn name(&self) -> MaybeLocal<String> {
        MaybeLocal::from_local(to_api_handle::<String>(DirectHandle::from_handle_string(self.function.name)))
    }

    pub unsafe fn block_count(&self) -> usize { self.function.blocks.size() }

    pub unsafe fn has_block_coverage(&self) -> bool { self.function.has_block_coverage }

    pub unsafe fn get_block_data(&self, i: usize) -> CoverageBlockData {
        CoverageBlockData::new(self.function.blocks.at_mut(i), shared_ptr::new_copy(self.coverage))
    }
}

impl CoverageScriptData {
    pub unsafe fn get_script(&self) -> Local<Script> {
        to_api_handle(DirectHandle::from_handle_script(self.script.script))
    }

    pub unsafe fn function_count(&self) -> usize { self.script.functions.size() }

    pub unsafe fn get_function_data(&self, i: usize) -> CoverageFunctionData {
        CoverageFunctionData::new(self.script.functions.at_mut(i), shared_ptr::new_copy(self.coverage))
    }

    pub unsafe fn construct(&self, index: usize, mut coverage: shared_ptr<debug_coverage::Coverage>) {
        let _coverage = rt::guard(coverage.p());
        self.m().script = coverage.at_mut(index);
        self.m().coverage = shared_ptr::new_move(coverage.p());
    }
}

impl Coverage {
    pub unsafe fn script_count(&self) -> usize { self.coverage.size() }

    pub unsafe fn get_script_data(&self, i: usize) -> CoverageScriptData {
        rt::local!(v = CoverageScriptData::construct(i, shared_ptr::new_copy(self.coverage)));
        *v
    }

    pub unsafe fn collect_precise(isolate: Ptr<v8_isolate::Isolate>) -> Self {
        Self::new(shared_ptr::from_unique_ptr(Ptr::to(
            &mut rt::scoped(debug_coverage::Coverage::collect_precise(isolate.cast())).0,
        )))
    }

    pub unsafe fn collect_best_effort(isolate: Ptr<v8_isolate::Isolate>) -> Self {
        Self::new(shared_ptr::from_unique_ptr(Ptr::to(
            &mut rt::scoped(debug_coverage::Coverage::collect_best_effort(isolate.cast())).0,
        )))
    }

    pub unsafe fn collect_wasm_data(isolate: Ptr<v8_isolate::Isolate>) -> Self {
        Self::new(shared_ptr::from_unique_ptr(Ptr::to(
            &mut rt::scoped(debug_coverage::Coverage::collect_wasm_data(isolate.cast())).0,
        )))
    }

    pub unsafe fn select_mode(isolate: Ptr<v8_isolate::Isolate>, mode: CoverageMode) {
        debug_coverage::Coverage::select_mode(isolate.cast(), mode);
    }
}

impl EphemeronTable {
    pub unsafe fn get(&self, isolate: Ptr<v8_isolate::Isolate>, key: Local<Value>) -> MaybeLocal<Value> {
        let i_isolate = isolate.cast::<Isolate>();
        let self_ = cast::<EphemeronHashTable, EphemeronHashTable, _, DirectHandle<EphemeronHashTable>>(
            Utils::open_direct_handle_ephemeron_table(self.p()),
        );
        let internal_key = Utils::open_direct_handle_data(key.deref().cast());
        rt::dcheck!(is_js_receiver(internal_key.deref_object()));
        let value = DirectHandle::<objects::Object, Handle<objects::Object>>::with_object_object(
            self_.lookup(internal_key),
            i_isolate,
        );
        if is_the_hole_object(value.deref_object()) {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_object(value))
    }

    pub unsafe fn set(&self, isolate: Ptr<v8_isolate::Isolate>, key: Local<Value>, value: Local<Value>) -> Local<Self> {
        let self_ = cast::<EphemeronHashTable, EphemeronHashTable, _, Handle_2<EphemeronHashTable>>(
            Utils::open_handle_ephemeron_table(self.p()),
        );
        let internal_key = Utils::open_direct_handle_data(key.deref().cast());
        let internal_value = Utils::open_direct_handle_data(value.deref().cast());
        rt::dcheck!(is_js_receiver(internal_key.deref_object()));
        let result =
            <DirectHandle<EphemeronHashTable>>::from_handle(ObjectHashTableBase::<
                EphemeronHashTable,
                EphemeronHashTableShape,
            >::put(
                isolate.cast(), self_, internal_key, internal_value
            ));
        to_api_handle(
            DirectHandle::<objects::Object, Handle<objects::Object>>::from_direct_handle_ephemeron_hash_table(result),
        )
    }

    pub unsafe fn make(isolate: Ptr<v8_isolate::Isolate>) -> Local<Self> {
        let i_isolate = isolate.cast::<Isolate>();
        let _api_scope = rt::scoped(EnterV8NoScriptNoExceptionScope::new(i_isolate));
        let table = <DirectHandle<EphemeronHashTable>>::from_handle(HashTable::<
            EphemeronHashTable,
            EphemeronHashTableShape,
        >::make(
            i_isolate,
            0,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        to_api_handle(
            DirectHandle::<objects::Object, Handle<objects::Object>>::from_direct_handle_ephemeron_hash_table(table),
        )
    }
}

impl AccessorPair {
    pub unsafe fn getter(&self) -> Local<Value> {
        let accessors = Utils::open_direct_handle_accessor_pair(self.p());
        let isolate = Isolate::Current();
        let getter =
            DirectHandle::<objects::Object, Handle<objects::Object>>::with_object_object(accessors.getter(), isolate);
        Utils::to_local_object(getter)
    }

    pub unsafe fn setter(&self) -> Local<Value> {
        let accessors = Utils::open_direct_handle_accessor_pair(self.p());
        let isolate = Isolate::Current();
        let setter =
            DirectHandle::<objects::Object, Handle<objects::Object>>::with_object_object(accessors.setter(), isolate);
        Utils::to_local_object(setter)
    }

    pub unsafe fn is_accessor_pair(that: Local<Value>) -> bool {
        is_accessor_pair(Utils::open_direct_handle_data(that.deref().cast()).deref_object())
    }
}

pub unsafe fn get_message_from_promise(p: Local<Promise>) -> MaybeLocal<Message> {
    let promise = Utils::open_direct_handle_promise(p.deref());
    let isolate = Isolate::Current();
    let key = <DirectHandle<Symbol>>::from_handle(isolate.factory().promise_debug_message_symbol());
    let maybe_message =
        DirectHandle::<objects::Object, Handle<objects::Object>>::from_handle(JSReceiver::get_data_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_promise(promise),
            DirectHandle::from_direct_handle_symbol(key),
            AllowAllocation::new(true),
        ));
    if !is_js_message_object(maybe_message.deref_object()) {
        return MaybeLocal::new();
    }
    MaybeLocal::from_local(to_api_handle::<Message>(
        DirectHandle::<objects::Object, Handle<objects::Object>>::from_direct_handle_js_message_object(cast::<
            JSMessageObject,
            objects::Object,
            _,
            _,
        >(
            maybe_message
        )),
    ))
}

pub unsafe fn record_async_stack_tagging_create_task_call(v8_isolate: Ptr<v8_isolate::Isolate>) {
    let isolate = v8_isolate.cast::<Isolate>();
    isolate.count_usage(UseCounterFeature::AsyncStackTaggingCreateTaskCall);
}

pub unsafe fn get_isolate_id(v8_isolate: Ptr<v8_isolate::Isolate>) -> usize {
    let isolate = v8_isolate.cast::<Isolate>();
    isolate.debug().isolate_id()
}

pub unsafe fn set_isolate_id(v8_isolate: Ptr<v8_isolate::Isolate>, id: usize) {
    let isolate = v8_isolate.cast::<Isolate>();
    isolate.debug().set_isolate_id(id);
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
        if isolate.is_execution_terminating() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        rt::object!(call_depth_scope = CallDepthScope::<false>::construct_with_context(isolate, context));
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(DebugPropertyIterator::create(
                isolate,
                Utils::open_direct_handle_object(object.deref()),
                skip_indices,
            ))
            .0,
        ))
    }
}

impl DebugPropertyIterator {
    pub unsafe fn advance(&self) -> Maybe<bool> {
        if self.isolate.is_execution_terminating() {
            return Maybe::<bool>::new_bool();
        }
        let context =
            Utils::to_local_native_context(direct_handle_tagged(self.isolate.context().native_context(), self.isolate));
        rt::object!(call_depth_scope = CallDepthScope::<false>::construct_with_context(self.isolate, context));
        if !self.advance_internal() {
            rt::dcheck!(self.isolate.has_exception());
            return Maybe::<bool>::new_bool();
        }
        just(true)
    }
}
