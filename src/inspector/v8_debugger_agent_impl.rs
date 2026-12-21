// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger-agent-impl.cc, src/inspector/v8-debugger-agent-impl.h

use std::marker::PhantomData;
use std::ptr;
use crate::gen_::src::inspector::protocol::{Debugger, Protocol};
use crate::gen_::src::inspector::protocol::Debugger::{
    ALL_UNAVAILABLE, AMBIGUOUS, ANY, ASSERT, BEFORE_SCRIPT_EXECUTION, BEFORE_SCRIPT_WITH_SOURCE_MAP_EXECUTION, Backend,
    CallFrame, CallFrameBuilder, DEBUGGER_STATEMENT, DEBUG_COMMAND, DebugSymbols, DebugSymbolsBuilder, EMBEDDED_DWARF,
    EXCEPTION, EXTERNAL_DWARF, Frontend, INSTRUMENTATION, JAVA_SCRIPT, Location, LocationBuilder, NO_VARIABLES, OOM,
    OTHER, PROMISE_REJECTION, ResolvedBreakpoint, SOURCE_MAP, STEP, STEP_INTO, Scope, ScopeBuilder, ScriptPosition,
    TYPE_ENUM_BLOCK, TYPE_ENUM_CALL, TYPE_ENUM_CATCH, TYPE_ENUM_CLOSURE, TYPE_ENUM_EVAL, TYPE_ENUM_GLOBAL,
    TYPE_ENUM_LOCAL, TYPE_ENUM_MODULE, TYPE_ENUM_RETURN, TYPE_ENUM_SCRIPT, TYPE_ENUM_WITH, WASM_EXPRESSION_STACK,
    WEB_ASSEMBLY, WasmDisassemblyChunk,
};
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ListValue};
use crate::gen_::src::inspector::protocol::Runtime::{
    CallArgument, ExceptionDetails, REMOTE_OBJECT_TYPE_ENUM_UNDEFINED, RemoteObject, RemoteObjectBuilder, StackTrace,
    StackTraceId, StackTraceIdBuilder,
};
use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_inspector::{ClientTrustLevel, SelectorType, V8StackTraceId, V8URLBreakpoint};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, New, NewWithZone};
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::String;
use crate::include::v8_value::Value;
use crate::lib::map;
use crate::lib::algorithm::{find_if, find_ptr_wrap_iter, lower_bound_with_comp};
use crate::lib::deque::deque;
use crate::lib::iterator::{distance, eq_wrap_iter, sub_wrap_iter};
use crate::lib::map::{MapBreakpointInfo, MapDisassemblyCollectorImpl, MapLocation, ne};
use crate::lib::memory::{
    UniquePtrI32VectorDefaultDelete, UniquePtrString16Vector, allocator, default_delete, make_unique, shared_ptr,
    unique_ptr,
};
use crate::lib::optional::{
    OptionalBinary, OptionalString16, __optional_destruct_base, __optional_storage_base, optional_2,
};
use crate::lib::span::span;
use crate::lib::string::{add_str, add_string, string};
use crate::lib::tree::__tree_node;
use crate::lib::tuple::IGNORE_STATIC;
use crate::lib::unordered_map::{
    UnorderedMapI32Pair, UnorderedMapI32VectorString16, UnorderedMapString16, UnorderedMapV8DebuggerScript, eq,
};
use crate::lib::unordered_set::UnorderedSetString16;
use crate::lib::utility::{PairString16, PairString16ConstLocation, eq_2, make_pair, make_pair_2, pair};
use crate::lib::vector::{
    VectorBreakLocation, VectorCallFrame, VectorDebugSymbols, VectorI32PairI32, VectorLocation, VectorLocationRange,
    VectorResolvedBreakpoint, VectorScope, VectorScriptPosition, VectorSearchMatch_2, VectorV8DebuggerScriptSharedPtr,
    VectorV8DebuggerScriptUniquePtr, vector,
};
use crate::opaque::ValueTypeLocation;
use crate::src::base::enum_set::BreakReasons;
use crate::src::base::numerics::safe_conversions::{
    SATURATE_FAST_OP_IS_SUPPORTED, SaturateFastOpF64, checked_cast_i32_usize, saturated_cast,
};
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImplUnsigned;
use crate::src::base::vector::vector_of;
use crate::src::common::globals::MAX_INT;
use crate::src::copies::lib::algorithm::upper_bound_first_i32;
use crate::src::copies::lib::memory::make_unique_v8_regex;
use crate::src::debug::interface_types;
use crate::src::debug::debug_interface::{
    BreakReason, DebugSymbolsType, DisallowGarbageCollectionScope, DisassemblyCollector, ExceptionBreakState,
    ExceptionType, ScopeIterator, ScopeIteratorScopeType, ScopeIteratorVariableInfo, StackTraceIterator,
    WasmScriptDebugSymbols, disassemble, get_debugging_id, set_function_breakpoint, set_return_value,
};
use crate::src::debug::debug_stack_trace_iterator::DebugStackTraceIterator;
use crate::src::debug::interface_types::{BreakLocation, BreakLocationType};
use crate::src::inspector::crc32::compute_crc32;
use crate::src::inspector::injected_script::{CallFrameScope, InjectedScript, InjectedScriptContextScope, ObjectScope};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::remote_object_id::RemoteCallFrameId;
use crate::src::inspector::search_util::{
    find_debug_id, find_source_map_url, find_source_url, search_in_text_by_lines_impl,
};
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::src::inspector::string_util::{
    Binary, stack_trace_id_to_string, to_protocol_string, to_protocol_string_with_type_check, to_string16, to_v8_string,
};
use crate::src::inspector::v8_debugger::{V8Debugger, WrapMode, WrapOptions, WrapSerializationOptions};
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_debugger_script::{V8DebuggerScript, V8DebuggerScriptLanguage};
use crate::src::inspector::v8_inspector_impl::{EvaluateScope, V8InspectorImpl};
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_regex::V8Regex;
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, V8StackTraceImpl};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::json::convert_json_to_cbor_u16;
use crate::third_party::inspector_protocol::crdtp::protocol_core::ProtocolObject;
use rt::{Place as _, Ptr, Text as _};

pub type BreakpointType = i32;
pub mod breakpoint_type {
    pub const BY_URL: i32 = 1;
    pub const BY_URL_REGEX: i32 = 2;
    pub const BY_SCRIPT_HASH: i32 = 3;
    pub const BY_SCRIPT_ID: i32 = 4;
    pub const DEBUG_COMMAND: i32 = 5;
    pub const MONITOR_COMMAND: i32 = 6;
    pub const BREAKPOINT_AT_ENTRY: i32 = 7;
    pub const INSTRUMENTATION_BREAKPOINT: i32 = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerAgentImpl {
    pub base: Backend,
    pub m_inspector: Ptr<V8InspectorImpl>,
    pub m_debugger: Ptr<V8Debugger>,
    pub m_session: Ptr<V8InspectorSessionImpl>,
    pub m_enable_state: EnableState,
    pub m_state: Ptr<DictionaryValue>,
    pub m_frontend: Frontend,
    pub m_isolate: Ptr<Isolate>,
    pub m_scripts: UnorderedMapV8DebuggerScript,
    pub m_breakpoint_id_to_debugger_breakpoint_ids: UnorderedMapI32VectorString16,
    pub m_debugger_breakpoint_id_to_breakpoint_id: UnorderedMapString16,
    pub m_wasm_disassemblies: MapDisassemblyCollectorImpl,
    pub m_next_wasm_disassembly_stream_id: usize,
    pub m_max_script_cache_size: usize,
    pub m_cached_script_size: usize,
    pub m_cached_scripts: deque<CachedScript>,
    pub m_break_reason: vector<PairString16, allocator<PairString16>>,
    pub m_skip_all_pauses: bool,
    pub m_skip_all_pauses_from_embedder: bool,
    pub m_breakpoints_active: bool,
    pub m_instrumentation_finished: bool,
    pub m_skip_anonymous_scripts: bool,
    pub m_blackbox_pattern: unique_ptr<V8Regex, default_delete<V8Regex>>,
    pub m_blackboxed_positions: UnorderedMapI32Pair,
    pub m_skip_list: UnorderedMapI32Pair,
    pub m_enter_ranges: UnorderedMapI32Pair,
    pub m_blackboxed_execution_contexts: UnorderedSetString16,
    pub m_url_breakpoints: MapBreakpointInfo,
}

rt::derives!(V8DebuggerAgentImpl, base: Backend);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BreakpointSource {
    UserBreakpointSource,
    DebugCommandBreakpointSource,
    MonitorCommandBreakpointSource,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnableState {
    Disabled,
    Enabled,
    /// This is the same as 'disabled', but it cannot become enabled
    /// again.
    Stopping,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedScript {
    pub script_id: String16,
    pub source: String16,
    pub bytecode: vector<u8, allocator<u8>>,
}

impl CachedScript {
    #[inline]
    pub unsafe fn size(&self) -> usize {
        self.source.length().wrapping_mul(size_of::<u16>()).wrapping_add(self.bytecode.size())
    }
}

impl rt::Destroy for CachedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut CachedScript) { CachedScript::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakpointInfo {
    pub line_number: i32,
    pub column_number: optional_2<i32>,
    pub breakpoint_type: BreakpointType,
    pub selector: String16,
    pub condition: String16,
}

impl rt::Destroy for BreakpointInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakpointInfo) { BreakpointInfo::destroy(&*this) }
}

impl V8DebuggerAgentImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<V8DebuggerAgentImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn enabled(&self) -> bool { matches!(self.m_enable_state, EnableState::Enabled) }

    #[inline]
    pub unsafe fn instrumentation_finished(&self) -> bool { self.m_instrumentation_finished }
}

impl CachedScript {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            script_id: String16::new_move(other.script_id.p()),
            source: String16::new_move(other.source.p()),
            bytecode: vector::new_move(other.bytecode.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.bytecode.destroy();
        self.source.destroy();
        self.script_id.destroy();
    }
}

impl BreakpointInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            line_number: 0,
            column_number: optional_2::new(),
            breakpoint_type: 0,
            selector: String16::new(),
            condition: String16::new(),
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().line_number = other.line_number;
        self.m().column_number = other.column_number;
        self.m().breakpoint_type = other.breakpoint_type;
        self.selector.assign_move(other.selector.p());
        self.condition.assign_move(other.condition.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.condition.destroy();
        self.selector.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerAgentImplVtable {
    pub destroy: unsafe fn(*mut V8DebuggerAgentImpl),
    pub delete: unsafe fn(*mut V8DebuggerAgentImpl),
    pub continue_to_location: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize, *mut OptionalString16),
    pub disable: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl),
    pub enable: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, optional_2<f64>, *mut String16),
    pub evaluate_on_call_frame: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *const String16,
        *mut OptionalString16,
        u16,
        u16,
        u16,
        u16,
        u16,
        optional_2<f64>,
        usize,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ),
    pub get_possible_breakpoints: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        usize,
        usize,
        u16,
        *mut unique_ptr<VectorBreakLocation, default_delete<VectorBreakLocation>>,
    ),
    pub get_script_source:
        unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16, *mut String16, *mut OptionalBinary),
    pub disassemble_wasm_module: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *mut OptionalString16,
        *mut i32,
        *mut UniquePtrI32VectorDefaultDelete,
        *mut unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>,
    ),
    pub next_wasm_disassembly_chunk: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *mut unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>,
    ),
    pub get_wasm_bytecode: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16, *mut Binary),
    pub get_stack_trace: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        usize,
        *mut unique_ptr<StackTrace, default_delete<StackTrace>>,
    ),
    pub pause: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl),
    pub pause_on_async_call: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize),
    pub remove_breakpoint: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16),
    pub restart_frame: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *mut OptionalString16,
        *mut unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>,
        *mut unique_ptr<StackTrace, default_delete<StackTrace>>,
        *mut unique_ptr<StackTraceId, default_delete<StackTraceId>>,
    ),
    pub resume: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, u16),
    pub search_in_content: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *const String16,
        u16,
        u16,
        *mut unique_ptr<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>>,
    ),
    pub set_async_call_stack_depth: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, i32),
    pub set_blackbox_execution_contexts: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize),
    pub set_blackbox_patterns: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize, u16),
    pub set_blackboxed_ranges: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16, usize),
    pub set_breakpoint: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        usize,
        *mut OptionalString16,
        *mut String16,
        *mut unique_ptr<Location, default_delete<Location>>,
    ),
    pub set_instrumentation_breakpoint:
        unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16, *mut String16),
    pub set_breakpoint_by_url: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        i32,
        *mut OptionalString16,
        *mut OptionalString16,
        *mut OptionalString16,
        usize,
        *mut OptionalString16,
        *const String16,
        *mut String16,
        *mut unique_ptr<VectorLocation, default_delete<VectorLocation>>,
    ),
    pub set_breakpoint_on_function_call: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *mut OptionalString16,
        *mut String16,
    ),
    pub set_breakpoints_active: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, bool),
    pub set_pause_on_exceptions: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16),
    pub set_return_value: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize),
    pub set_script_source: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *const String16,
        u16,
        u16,
        *mut unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>,
        *mut optional_2<bool>,
        *mut unique_ptr<StackTrace, default_delete<StackTrace>>,
        *mut unique_ptr<StackTraceId, default_delete<StackTraceId>>,
        *mut String16,
        *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ),
    pub set_skip_all_pauses: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, bool),
    pub set_variable_value:
        unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, i32, *const String16, usize, *const String16),
    pub step_into: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, u16, usize),
    pub step_out: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl),
    pub step_over: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize, usize),
}

pub static V8_DEBUGGER_AGENT_IMPL_VTABLE: rt::Const<(rt::VTable<V8DebuggerAgentImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: V8DebuggerAgentImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            continue_to_location: |p0, p1, p2, p3| unsafe {
                (*p1).continue_to_location(Ptr::new(p0), rt::same_bytes(p2), Ptr::new(p3))
            },
            disable: |p0, p1| unsafe { (*p1).disable(Ptr::new(p0)) },
            enable: |p0, p1, p2, p3| unsafe { (*p1).enable(Ptr::new(p0), p2, Ptr::new(p3)) },
            evaluate_on_call_frame: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13| unsafe {
                (*p1).evaluate_on_call_frame(
                    Ptr::new(p0),
                    Ptr::new(p2),
                    Ptr::new(p3),
                    Ptr::new(p4),
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                    rt::same_bytes(p7),
                    rt::same_bytes(p8),
                    rt::same_bytes(p9),
                    p10,
                    rt::same_bytes(p11),
                    Ptr::new(p12),
                    Ptr::new(p13),
                )
            },
            get_possible_breakpoints: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p1).get_possible_breakpoints(
                    Ptr::new(p0),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    Ptr::new(p5),
                )
            },
            get_script_source: |p0, p1, p2, p3, p4| unsafe {
                (*p1).get_script_source(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
            },
            disassemble_wasm_module: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p1).disassemble_wasm_module(
                    Ptr::new(p0),
                    Ptr::new(p2),
                    Ptr::new(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            next_wasm_disassembly_chunk: |p0, p1, p2, p3| unsafe {
                (*p1).next_wasm_disassembly_chunk(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3))
            },
            get_wasm_bytecode: |p0, p1, p2, p3| unsafe {
                (*p1).get_wasm_bytecode(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3))
            },
            get_stack_trace: |p0, p1, p2, p3| unsafe {
                (*p1).get_stack_trace(Ptr::new(p0), rt::same_bytes(p2), Ptr::new(p3))
            },
            pause: |p0, p1| unsafe { (*p1).pause(Ptr::new(p0)) },
            pause_on_async_call: |p0, p1, p2| unsafe { (*p1).pause_on_async_call(Ptr::new(p0), rt::same_bytes(p2)) },
            remove_breakpoint: |p0, p1, p2| unsafe { (*p1).remove_breakpoint(Ptr::new(p0), Ptr::new(p2)) },
            restart_frame: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p1).restart_frame(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5), Ptr::new(p6))
            },
            resume: |p0, p1, p2| unsafe { (*p1).resume(Ptr::new(p0), rt::same_bytes(p2)) },
            search_in_content: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p1).search_in_content(
                    Ptr::new(p0),
                    Ptr::new(p2),
                    Ptr::new(p3),
                    rt::same_bytes(p4),
                    rt::same_bytes(p5),
                    Ptr::new(p6),
                )
            },
            set_async_call_stack_depth: |p0, p1, p2| unsafe { (*p1).set_async_call_stack_depth(Ptr::new(p0), p2) },
            set_blackbox_execution_contexts: |p0, p1, p2| unsafe {
                (*p1).set_blackbox_execution_contexts(Ptr::new(p0), rt::same_bytes(p2))
            },
            set_blackbox_patterns: |p0, p1, p2, p3| unsafe {
                (*p1).set_blackbox_patterns(Ptr::new(p0), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            set_blackboxed_ranges: |p0, p1, p2, p3| unsafe {
                (*p1).set_blackboxed_ranges(Ptr::new(p0), Ptr::new(p2), rt::same_bytes(p3))
            },
            set_breakpoint: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p1).set_breakpoint(Ptr::new(p0), rt::same_bytes(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5))
            },
            set_instrumentation_breakpoint: |p0, p1, p2, p3| unsafe {
                (*p1).set_instrumentation_breakpoint(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3))
            },
            set_breakpoint_by_url: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10| unsafe {
                (*p1).set_breakpoint_by_url(
                    Ptr::new(p0),
                    p2,
                    Ptr::new(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    rt::same_bytes(p6),
                    Ptr::new(p7),
                    Ptr::new(p8),
                    Ptr::new(p9),
                    Ptr::new(p10),
                )
            },
            set_breakpoint_on_function_call: |p0, p1, p2, p3, p4| unsafe {
                (*p1).set_breakpoint_on_function_call(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
            },
            set_breakpoints_active: |p0, p1, p2| unsafe { (*p1).set_breakpoints_active(Ptr::new(p0), p2) },
            set_pause_on_exceptions: |p0, p1, p2| unsafe { (*p1).set_pause_on_exceptions(Ptr::new(p0), Ptr::new(p2)) },
            set_return_value: |p0, p1, p2| unsafe { (*p1).set_return_value(Ptr::new(p0), rt::same_bytes(p2)) },
            set_script_source: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11| unsafe {
                (*p1).set_script_source(
                    Ptr::new(p0),
                    Ptr::new(p2),
                    Ptr::new(p3),
                    rt::same_bytes(p4),
                    rt::same_bytes(p5),
                    Ptr::new(p6),
                    Ptr::new(p7),
                    Ptr::new(p8),
                    Ptr::new(p9),
                    Ptr::new(p10),
                    Ptr::new(p11),
                )
            },
            set_skip_all_pauses: |p0, p1, p2| unsafe { (*p1).set_skip_all_pauses(Ptr::new(p0), p2) },
            set_variable_value: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p1).set_variable_value(Ptr::new(p0), p2, Ptr::new(p3), rt::same_bytes(p4), Ptr::new(p5))
            },
            step_into: |p0, p1, p2, p3| unsafe {
                (*p1).step_into(Ptr::new(p0), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            step_out: |p0, p1| unsafe { (*p1).step_out(Ptr::new(p0)) },
            step_over: |p0, p1, p2, p3| unsafe {
                (*p1).step_over(Ptr::new(p0), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },));

rt::forward!(CachedScript as NewWithZone<Ptr<CachedScript>, false, (), (), (), false>: new(other: Ptr<CachedScript>) -> Self = Self::new_move);
rt::forward!(BreakpointInfo as New: new() -> Self = Self::new);

pub static PAUSE_ON_EXCEPTIONS_STATE: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"pauseOnExceptionsState"));

pub static ASYNC_CALL_STACK_DEPTH: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"asyncCallStackDepth"));

pub static BLACKBOX_PATTERN: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"blackboxPattern"));

pub static SKIP_ANONYMOUS_SCRIPTS: rt::Const<[i8; 21]> = rt::Const::new(rt::chars(b"skipAnonymousScripts"));

pub static DEBUGGER_ENABLED: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"debuggerEnabled"));

pub static BREAKPOINTS_ACTIVE_WHEN_ENABLED: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"breakpointsActive"));

pub static SKIP_ALL_PAUSES: rt::Const<[i8; 14]> = rt::Const::new(rt::chars(b"skipAllPauses"));

pub static BREAKPOINT_HINTS: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"breakpointHints"));

pub static BREAKPOINT_HINT_TEXT: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"text"));

pub static BREAKPOINT_HINT_PREFIX_HASH: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"prefixHash"));

pub static BREAKPOINT_HINT_PREFIX_LENGTH: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"prefixLen"));

pub static INSTRUMENTATION_BREAKPOINTS: rt::Const<[i8; 27]> = rt::Const::new(rt::chars(b"instrumentationBreakpoints"));

pub static MAX_SCRIPT_CACHE_SIZE: rt::Const<[i8; 19]> = rt::Const::new(rt::chars(b"maxScriptCacheSize"));

pub static BACKTRACE_OBJECT_GROUP: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"backtrace"));

pub static DEBUGGER_NOT_ENABLED: rt::Const<[i8; 30]> = rt::Const::new(rt::chars(b"Debugger agent is not enabled"));

pub static DEBUGGER_NOT_PAUSED: rt::Const<[i8; 41]> =
    rt::Const::new(rt::chars(b"Can only perform operation while paused."));

pub const BREAKPOINT_HINT_MAX_LENGTH: usize = 128;

pub const BREAKPOINT_HINT_MAX_SEARCH_OFFSET: isize = 80 * 10;

/// Limit the number of breakpoints returned, as we otherwise may exceed
/// the maximum length of a message in mojo (see https://crbug.com/1105172).
pub const MAX_NUM_BREAKPOINTS: usize = 1000;

/// TODO(1099680): getScriptSource and getWasmBytecode return Wasm wire bytes
/// as protocol::Binary, which is encoded as JSON string in the communication
/// to the DevTools front-end and hence leads to either crashing the renderer
/// that is being debugged or the renderer that's running the front-end if we
/// allow arbitrarily big Wasm byte sequences here. Ideally we would find a
/// different way to transfer the wire bytes (middle- to long-term), but as a
/// short-term solution, we should at least not crash.
pub const WASM_BYTECODE_MAX_LENGTH: usize = (String::MAX_LENGTH / 4 * 3) as usize;

pub static WASM_BYTECODE_EXCEEDS_TRANSFER_LIMIT: rt::Const<[i8; 48]> =
    rt::Const::new(rt::chars(b"WebAssembly bytecode exceeds the transfer limit"));

pub unsafe fn generate_breakpoint_id_string16(
    ret: Ptr<String16>,
    type_: BreakpointType,
    script_selector: Ptr<String16>,
    line_number: i32,
    column_number: i32,
) {
    rt::object!(builder = String16Builder::construct());
    builder.append_number(type_);
    builder.append_i8(b':' as i8);
    builder.append_number(line_number);
    builder.append_i8(b':' as i8);
    builder.append_number(column_number);
    builder.append_i8(b':' as i8);
    builder.append(script_selector);
    builder.to_string(ret);
}

pub unsafe fn generate_breakpoint_id(ret: Ptr<String16>, type_: BreakpointType, function: Local<Function>) {
    rt::object!(builder = String16Builder::construct());
    builder.append_number(type_);
    builder.append_i8(b':' as i8);
    builder.append_number(get_debugging_id(function));
    builder.to_string(ret);
}

pub unsafe fn generate_instrumentation_breakpoint_id(ret: Ptr<String16>, instrumentation: Ptr<String16>) {
    rt::object!(builder = String16Builder::construct());
    builder.append_number(breakpoint_type::INSTRUMENTATION_BREAKPOINT);
    builder.append_i8(b':' as i8);
    builder.append(instrumentation);
    builder.to_string(ret);
}

pub unsafe fn parse_breakpoint_id(
    breakpoint_id: Ptr<String16>,
    type_: Ptr<BreakpointType>,
    script_selector: Ptr<String16>,
    line_number: Ptr<i32>,
    column_number: Ptr<i32>,
) -> bool {
    let type_line_separator = breakpoint_id.find_u16(b':' as u16, 0);
    if type_line_separator == String16::NOT_FOUND {
        return false;
    }
    let raw_type: i32 = {
        rt::object!(String16, t = breakpoint_id.substring(0, type_line_separator));
        t.to_integer(Ptr::null())
    };
    if raw_type < breakpoint_type::BY_URL || raw_type > breakpoint_type::INSTRUMENTATION_BREAKPOINT {
        return false;
    }
    if !type_.is_null() {
        *type_.m() = raw_type;
    }
    if raw_type == breakpoint_type::DEBUG_COMMAND
        || raw_type == breakpoint_type::MONITOR_COMMAND
        || raw_type == breakpoint_type::BREAKPOINT_AT_ENTRY
        || raw_type == breakpoint_type::INSTRUMENTATION_BREAKPOINT
    {
        // The script and source position are not encoded in this case.
        return true;
    }
    let line_column_separator = breakpoint_id.find_u16(b':' as u16, type_line_separator + 1);
    if line_column_separator == String16::NOT_FOUND {
        return false;
    }
    let column_selector_separator = breakpoint_id.find_u16(b':' as u16, line_column_separator + 1);
    if column_selector_separator == String16::NOT_FOUND {
        return false;
    }
    if !script_selector.is_null() {
        rt::object!(
            String16,
            t = breakpoint_id.substring(column_selector_separator + 1, (2147483647u32 * 2 + 1) as usize)
        );
        script_selector.assign_move(t);
    }
    if !line_number.is_null() {
        rt::object!(
            String16,
            t = breakpoint_id.substring(
                type_line_separator + 1,
                line_column_separator.wrapping_sub(type_line_separator).wrapping_sub(1)
            )
        );
        *line_number.m() = t.to_integer(Ptr::null());
    }
    if !column_number.is_null() {
        rt::object!(
            String16,
            t = breakpoint_id.substring(
                line_column_separator + 1,
                column_selector_separator.wrapping_sub(line_column_separator).wrapping_sub(1)
            )
        );
        *column_number.m() = t.to_integer(Ptr::null());
    }
    true
}

pub unsafe fn position_comparator(a: pair<i32, i32>, b: pair<i32, i32>) -> bool {
    if a.first != b.first {
        return a.first < b.first;
    }
    a.second < b.second
}

pub unsafe fn position_comparator_plain(p0: *const pair<i32, i32>, p1: *const pair<i32, i32>) -> bool {
    position_comparator(*p0, *p1)
}

/// {ranges} is a sorted list of [start, end) pairs, flattened into a single
/// vector: [ranges[0], ranges[1]), [ranges[2], ranges[3]), ... A trailing
/// start without an end extends to the end of the script.
/// Returns true, iff [start, end) lies within a single range of {ranges}.
pub unsafe fn is_within_one_range(
    ranges: Ptr<VectorI32PairI32>,
    start: Ptr<interface_types::Location>,
    end: Ptr<interface_types::Location>,
) -> bool {
    // The first boundary strictly after {start}. Its index is odd iff {start}
    // lies within [ranges[2k], ranges[2k+1]).
    let it_start_range = upper_bound_first_i32(
        ranges.begin(),
        ranges.end(),
        Ptr::to(&mut make_pair::<i32, i32, _, _, i32, i32>(start.get_line_number(), start.get_column_number())),
        Some(position_comparator_plain),
    );
    let it_end_range =
        lower_bound_with_comp::<_, _, Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>>(
            it_start_range,
            ranges.end(),
            Ptr::to(&mut make_pair::<i32, i32, _, _, i32, i32>(end.get_line_number(), end.get_column_number())),
            Some(position_comparator_plain),
        );
    eq_wrap_iter(it_start_range, it_end_range) && distance(ranges.begin(), it_start_range) % 2 != 0
}

pub unsafe fn breakpoint_hint(
    script: Ptr<V8DebuggerScript>,
    breakpoint_line_number: i32,
    breakpoint_column_number: i32,
    actual_line_number: i32,
    actual_column_number: i32,
) -> unique_ptr<DictionaryValue, default_delete<DictionaryValue>> {
    let mut actual_offset: i32 = 0;
    let mut breakpoint_offset: i32 = 0;
    if !(*script).offset(actual_line_number, actual_column_number).to(actual_offset.p())
        || !(*script).offset(breakpoint_line_number, breakpoint_column_number).to(breakpoint_offset.p())
    {
        return unique_ptr::new();
    }
    let mut hint_object = DictionaryValue::create();
    let _hint_object = rt::guard(hint_object.p());
    rt::object!(String16, raw_hint = script.source(actual_offset as usize, BREAKPOINT_HINT_MAX_LENGTH));
    let offset_and_length = raw_hint.get_trimmed_offset_and_length();
    rt::object!(String16, mut hint = raw_hint.substring(offset_and_length.first, offset_and_length.second));
    let mut i: usize = 0;
    while i < hint.length() {
        if hint.index(i) == 13 || hint.index(i) == b'\n' as u16 || hint.index(i) == b';' as u16 {
            {
                rt::object!(String16, t = hint.substring(0, i));
                hint.assign_move(t);
            }
            break;
        }
        i += 1;
    }
    {
        rt::temp!(t, String16);
        hint_object.set_string(
            {
                t.p().construct_from_str(BREAKPOINT_HINT_TEXT.p().cast());
                t.live()
            },
            hint.p(),
        );
    }
    // Also store the hash of the text between the requested breakpoint location
    // and the actual breakpoint location. If we see the same prefix text next
    // time, we will keep the breakpoint at the same location (so that
    // breakpoints do not slide around on reloads without any edits).
    if breakpoint_offset <= actual_offset {
        let length = (actual_offset.wrapping_sub(breakpoint_offset) as usize).wrapping_add(offset_and_length.first);
        rt::object!(String16, prefix = script.source(breakpoint_offset as usize, length));
        let crc32 = compute_crc32(prefix);
        {
            rt::temp!(t, String16);
            hint_object.set_integer(
                {
                    t.p().construct_from_str(BREAKPOINT_HINT_PREFIX_HASH.p().cast());
                    t.live()
                },
                crc32,
            );
        }
        rt::temp!(t, String16);
        hint_object.set_integer(
            {
                t.p().construct_from_str(BREAKPOINT_HINT_PREFIX_LENGTH.p().cast());
                t.live()
            },
            checked_cast_i32_usize(length),
        );
    }
    core::mem::forget(_hint_object);
    hint_object
}

pub unsafe fn adjust_breakpoint_location(
    script: Ptr<V8DebuggerScript>,
    hint_object: Ptr<DictionaryValue>,
    line_number: Ptr<i32>,
    column_number: Ptr<i32>,
) {
    if *line_number < script.start_line() || *line_number > script.end_line() {
        return;
    }
    if *line_number == script.start_line() && *column_number < script.start_column() {
        return;
    }
    if *line_number == script.end_line() && script.end_column() < *column_number {
        return;
    }
    let mut source_offset: i32 = 0;
    if !(*script).offset(*line_number, *column_number).to(source_offset.p()) {
        return;
    }
    let mut prefix_length: i32 = 0;
    {
        rt::object!(t = String16::construct_from_str(BREAKPOINT_HINT_PREFIX_LENGTH.p().cast()));
        hint_object.get_integer(t, prefix_length.p());
    }
    rt::scoped!(String16, hint = String16::new());
    if {
        rt::object!(t = String16::construct_from_str(BREAKPOINT_HINT_TEXT.p().cast()));
        !hint_object.get_string(t, hint.p()) || hint.is_empty()
    } {
        return;
    }
    let search_region_offset = (source_offset as isize - BREAKPOINT_HINT_MAX_SEARCH_OFFSET).max(0);
    let offset = (source_offset as isize).wrapping_sub(search_region_offset) as usize;
    let search_region_size = offset.wrapping_add(
        BREAKPOINT_HINT_MAX_SEARCH_OFFSET.max((prefix_length as usize).wrapping_add(hint.length()) as isize) as usize,
    );
    rt::object!(String16, search_area = script.source(search_region_offset as usize, search_region_size));
    // Let us see if the breakpoint hint text appears at the same location
    // as before, with the same prefix text in between. If yes, then we just use
    // that position.
    let mut prefix_hash: i32 = 0;
    if {
        rt::object!(t = String16::construct_from_str(BREAKPOINT_HINT_PREFIX_HASH.p().cast()));
        rt::temp!(t_2, String16);
        hint_object.get_integer(t, prefix_hash.p())
            && offset.wrapping_add(prefix_length as usize).wrapping_add(hint.length()) <= search_area.length()
            && (*{
                search_area.substring(t_2.p(), offset.wrapping_add(prefix_length as usize), hint.length());
                t_2.live()
            })
            .eq(hint.p())
            && {
                rt::object!(String16, t_3 = search_area.substring(offset, prefix_length as usize));
                compute_crc32(t_3) == prefix_hash
            }
    } {
        let hint_position =
            script.location((search_region_offset as i32).wrapping_add(offset as i32).wrapping_add(prefix_length));
        *line_number.m() = hint_position.get_line_number();
        *column_number.m() = hint_position.get_column_number();
        return;
    }
    let next_match = search_area.find(hint.p(), offset);
    let prev_match = search_area.reverse_find(hint.p(), offset);
    if next_match == String16::NOT_FOUND && prev_match == String16::NOT_FOUND {
        return;
    }
    let mut best_match: usize = if next_match == String16::NOT_FOUND
        || next_match > offset.wrapping_add(BREAKPOINT_HINT_MAX_SEARCH_OFFSET as usize)
    {
        prev_match
    } else if prev_match == String16::NOT_FOUND {
        next_match
    } else if next_match.wrapping_sub(offset) < offset.wrapping_sub(prev_match) {
        next_match
    } else {
        prev_match
    };
    best_match = best_match.wrapping_add(search_region_offset as usize);
    let hint_position = script.location(best_match as i32);
    if hint_position.is_empty() {
        return;
    }
    *line_number.m() = hint_position.get_line_number();
    *column_number.m() = hint_position.get_column_number();
}

pub unsafe fn break_location_type(ret: Ptr<String16>, type_: BreakLocationType) {
    match type_ {
        BreakLocationType::CallBreakLocation => {
            ret.construct_from_str(*TYPE_ENUM_CALL.p());
        }
        BreakLocationType::ReturnBreakLocation => {
            ret.construct_from_str(*TYPE_ENUM_RETURN.p());
        }
        BreakLocationType::DebuggerStatementBreakLocation => {
            ret.construct_from_str(*DEBUGGER_STATEMENT.p());
        }
        BreakLocationType::CommonBreakLocation => {
            *ret.m() = String16::new();
        }
    }
}

pub unsafe fn scope_type(ret: Ptr<String16>, type_: ScopeIteratorScopeType) {
    match type_ {
        ScopeIteratorScopeType::ScopeTypeGlobal => {
            ret.construct_from_str(*TYPE_ENUM_GLOBAL.p());
        }
        ScopeIteratorScopeType::ScopeTypeLocal => {
            ret.construct_from_str(*TYPE_ENUM_LOCAL.p());
        }
        ScopeIteratorScopeType::ScopeTypeWith => {
            ret.construct_from_str(*TYPE_ENUM_WITH.p());
        }
        ScopeIteratorScopeType::ScopeTypeClosure => {
            ret.construct_from_str(*TYPE_ENUM_CLOSURE.p());
        }
        ScopeIteratorScopeType::ScopeTypeCatch => {
            ret.construct_from_str(*TYPE_ENUM_CATCH.p());
        }
        ScopeIteratorScopeType::ScopeTypeBlock => {
            ret.construct_from_str(*TYPE_ENUM_BLOCK.p());
        }
        ScopeIteratorScopeType::ScopeTypeScript => {
            ret.construct_from_str(*TYPE_ENUM_SCRIPT.p());
        }
        ScopeIteratorScopeType::ScopeTypeEval => {
            ret.construct_from_str(*TYPE_ENUM_EVAL.p());
        }
        ScopeIteratorScopeType::ScopeTypeModule => {
            ret.construct_from_str(*TYPE_ENUM_MODULE.p());
        }
        ScopeIteratorScopeType::ScopeTypeWasmExpressionStack => {
            ret.construct_from_str(*WASM_EXPRESSION_STACK.p());
        }
    }
}

pub unsafe fn build_scopes(
    ret: Ptr<DispatchResponse>,
    isolate: Ptr<Isolate>,
    iterator: Ptr<ScopeIterator>,
    injected_script: Ptr<InjectedScript>,
    scopes: Ptr<unique_ptr<VectorScope, default_delete<VectorScope>>>,
) {
    scopes.assign_move::<(), (), ()>(Ptr::to(
        &mut rt::scoped(make_unique::<_, unique_ptr<VectorScope, default_delete<VectorScope>>>(VectorScope::new())).0,
    ));
    if injected_script.is_null() {
        DispatchResponse::success(ret);
        return;
    }
    if iterator.done() {
        DispatchResponse::success(ret);
        return;
    }
    while !iterator.done() {
        {
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, object = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
            {
                let a = Local::<Value>::from_local_object(iterator.get_object());
                rt::object!(t = String16::construct_from_str(BACKTRACE_OBJECT_GROUP.p().cast()));
                rt::scoped!(
                    WrapOptions,
                    t_3 = WrapOptions {
                        mode: WrapMode::IdOnly,
                        serialization_options: WrapSerializationOptions {
                            max_depth: MAX_INT,
                            additional_parameters: Global::new()
                        }
                    }
                );
                rt::object!(t_2 = WrapOptions::construct_move(t_3.p()));
                injected_script.wrap_object(ret, a, t, t_2, object.p());
            }
            let _result = rt::guard(ret);
            if !ret.is_success() {
                core::mem::forget(_result);
                return;
            }
            rt::scoped!(unique_ptr<Scope, default_delete<Scope>>, scope = {
                rt::scoped!(ScopeBuilder<0>, t = Scope::create());
                rt::temp!(t_2, String16);
                t.set_type({
                    scope_type(t_2.p(), iterator.get_type());
                    t_2.live()
                }).set_object(unique_ptr::new_move(object.p())).build()
            });
            rt::object!(
                String16,
                name = to_protocol_string_with_type_check(isolate, iterator.get_function_debug_name())
            );
            if !name.is_empty() {
                scope.set_name(name);
            }
            if iterator.has_location_info() {
                rt::object!(script_id = String16::from_integer(iterator.get_script_id()));
                let start = iterator.get_start_location();
                scope.set_start_location(
                    Ptr::to(&mut rt::scoped(Location::create()).0)
                        .set_script_id(script_id)
                        .set_line_number(start.get_line_number())
                        .set_column_number(start.get_column_number())
                        .build(),
                );
                let end = iterator.get_end_location();
                scope.set_end_location(
                    Ptr::to(&mut rt::scoped(Location::create()).0)
                        .set_script_id(script_id)
                        .set_line_number(end.get_line_number())
                        .set_column_number(end.get_column_number())
                        .build(),
                );
            }
            match iterator.get_variable_info() {
                ScopeIteratorVariableInfo::Empty => {
                    rt::temp!(t, String16);
                    scope.set_empty_reason({
                        t.p().construct_from_str(*NO_VARIABLES.p());
                        t.live()
                    });
                }
                ScopeIteratorVariableInfo::AllUnavailable => {
                    rt::temp!(t, String16);
                    scope.set_empty_reason({
                        t.p().construct_from_str(*ALL_UNAVAILABLE.p());
                        t.live()
                    });
                }
                ScopeIteratorVariableInfo::Available => {}
            }
            scopes.emplace_back_with_arg::<unique_ptr<Scope, default_delete<Scope>>, _>(scope.p());
        }
        iterator.advance();
    }
    DispatchResponse::success(ret);
}

pub unsafe fn get_or_create_object(object: Ptr<DictionaryValue>, key: Ptr<String16>) -> Ptr<DictionaryValue> {
    let mut value = object.get_object(key);
    if !value.is_null() {
        return value;
    }
    rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, new_dictionary = DictionaryValue::create());
    value = new_dictionary.get();
    object.set_object(key, unique_ptr::new_move(new_dictionary.p()));
    value
}

pub unsafe fn is_valid_position(ret: Ptr<DispatchResponse>, position: Ptr<ScriptPosition>) {
    if position.get_line_number() < 0 {
        DispatchResponse::server_error(
            ret,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"Position missing 'line' or 'line' < 0.".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        return;
    }
    if position.get_column_number() < 0 {
        DispatchResponse::server_error(
            ret,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"Position missing 'column' or 'column' < 0.".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        return;
    }
    DispatchResponse::success(ret);
}

pub unsafe fn is_valid_range_of_positions(ret: Ptr<DispatchResponse>, positions: Ptr<VectorI32PairI32>) {
    let mut i: usize = 1;
    while i < positions.size() {
        'next: {
            if positions.index(i.wrapping_sub(1)).first < positions.index(i).first {
                break 'next;
            }
            if positions.index(i.wrapping_sub(1)).first == positions.index(i).first
                && positions.index(i.wrapping_sub(1)).second < positions.index(i).second
            {
                break 'next;
            }
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Input positions array is not sorted or contains duplicate values.".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        i += 1;
    }
    DispatchResponse::success(ret);
}

pub unsafe fn hit_break_reason_encoded_as_other(break_reasons: BreakReasons) -> bool {
    // The listed break reasons are not explicitly encoded in CDP when
    // reporting the break. They are summarized as 'other'.
    let other_break_reasons = BreakReasons { bits: 161, _of: PhantomData };
    break_reasons.contains_any(other_break_reasons)
}

impl BreakpointInfo {
    pub unsafe fn from_url_breakpoint(ret: Ptr<Self>, info: Ptr<V8URLBreakpoint>) {
        let type_: BreakpointType = match info.selector_type {
            SelectorType::Url => breakpoint_type::BY_URL,
            SelectorType::UrlRegex => breakpoint_type::BY_URL_REGEX,
            SelectorType::ScriptHash => breakpoint_type::BY_SCRIPT_HASH,
        };
        ret.m().line_number = info.line_number;
        ret.m().column_number = info.column_number;
        ret.m().breakpoint_type = type_;
        to_string16(ret.selector.p(), info.selector.p());
        to_string16(ret.condition.p(), info.condition.p());
    }
}

impl V8DebuggerAgentImpl {
    pub unsafe fn construct(
        &self,
        session: Ptr<V8InspectorSessionImpl>,
        frontend_channel: Ptr<FrontendChannel>,
        state: Ptr<DictionaryValue>,
        embedder_breakpoints: Ptr<vector<V8URLBreakpoint, allocator<V8URLBreakpoint>>>,
    ) {
        *self.p().cast::<Backend>().m() = Backend::new();
        self.m().vptr = Ptr::new(rt::table!(V8_DEBUGGER_AGENT_IMPL_VTABLE));
        self.m().m_inspector = session.inspector();
        self.m().m_debugger = self.m_inspector.debugger();
        self.m().m_session = session;
        self.m().m_enable_state = EnableState::Disabled;
        self.m().m_state = state;
        self.m().m_frontend = Frontend::new(frontend_channel);
        self.m().m_isolate = self.m_inspector.isolate();
        self.m().m_scripts = UnorderedMapV8DebuggerScript::new();
        self.m().m_breakpoint_id_to_debugger_breakpoint_ids = UnorderedMapI32VectorString16::new();
        self.m().m_debugger_breakpoint_id_to_breakpoint_id = UnorderedMapString16::new();
        self.m_wasm_disassemblies.construct();
        self.m().m_next_wasm_disassembly_stream_id = 0;
        self.m().m_max_script_cache_size = 0;
        self.m().m_cached_script_size = 0;
        self.m().m_cached_scripts = deque::<CachedScript>::new();
        self.m().m_break_reason = vector::<PairString16, allocator<PairString16>>::new();
        self.m().m_skip_all_pauses = false;
        self.m().m_skip_all_pauses_from_embedder = false;
        self.m().m_breakpoints_active = false;
        self.m().m_instrumentation_finished = true;
        self.m().m_skip_anonymous_scripts = false;
        self.m().m_blackbox_pattern = unique_ptr::<V8Regex, default_delete<V8Regex>>::new();
        self.m().m_blackboxed_positions = UnorderedMapI32Pair::new();
        self.m().m_skip_list = UnorderedMapI32Pair::new();
        self.m().m_enter_ranges = UnorderedMapI32Pair::new();
        self.m().m_blackboxed_execution_contexts = UnorderedSetString16::new();
        self.m_url_breakpoints.construct();
        for bp in rt::each(embedder_breakpoints.begin_mut().__i, embedder_breakpoints.end_mut().__i) {
            rt::object!(String16, id = to_string16(bp.breakpoint_id.p()));
            rt::object!(info = BreakpointInfo::from_url_breakpoint(bp));
            self.m_url_breakpoints.index_copy(id).assign_move(info);
        }
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(V8_DEBUGGER_AGENT_IMPL_VTABLE));
        self.m_url_breakpoints.destroy();
        self.m_blackboxed_execution_contexts.destroy_2();
        self.m_enter_ranges.destroy();
        self.m_skip_list.destroy();
        self.m_blackboxed_positions.destroy();
        self.m_blackbox_pattern.destroy::<(), (), (), ()>();
        self.m_break_reason.destroy_2();
        self.m_cached_scripts.destroy_2::<5, 5>();
        self.m_wasm_disassemblies.destroy();
        self.m_debugger_breakpoint_id_to_breakpoint_id.destroy();
        self.m_breakpoint_id_to_debugger_breakpoint_ids.destroy();
        self.m_scripts.destroy();
        Backend::destroy(self);
    }

    pub unsafe fn enable_impl(&self) {
        self.m().m_enable_state = EnableState::Enabled;
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(DEBUGGER_ENABLED.p().cast());
                    t.live()
                },
                true,
            );
        }
        self.m_debugger.enable();
        rt::object!(
            VectorV8DebuggerScriptUniquePtr,
            compiled_scripts = self.m_debugger.get_compiled_scripts(self.m_session.context_group_id(), self.p())
        );
        for script in rt::each(compiled_scripts.begin_mut().__i, compiled_scripts.end_mut().__i) {
            self.did_parse_source(unique_ptr::new_move(script));
        }
        {
            rt::temp!(t, String16);
            self.m().m_breakpoints_active = self.m_state.boolean_property(
                {
                    t.p().construct_from_str(BREAKPOINTS_ACTIVE_WHEN_ENABLED.p().cast());
                    t.live()
                },
                true,
            );
        }
        if self.m_breakpoints_active {
            self.m_debugger.set_breakpoints_active(true);
        }
        if self.is_paused() {
            self.did_pause(
                0,
                Local::new(),
                Ptr::to(&mut rt::scoped(vector::<i32, allocator<i32>>::new()).0),
                ExceptionType::Exception,
                false,
                BreakReasons { bits: 1, _of: PhantomData },
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Part of the protocol.
    pub unsafe fn enable(
        &self,
        ret: Ptr<DispatchResponse>,
        max_scripts_cache_size: optional_2<f64>,
        out_debugger_id: Ptr<String16>,
    ) {
        if matches!(self.m_enable_state, EnableState::Stopping) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(&mut rt::scoped(string::with_value(c"Debugger is stopping".p(), rt::zeroed!(allocator<i8>))).0),
            );
            return;
        }
        self.m().m_max_script_cache_size = saturated_cast::<
            usize,
            _,
            { SATURATE_FAST_OP_IS_SUPPORTED },
            SaturateFastOpF64<usize>,
            DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
        >(max_scripts_cache_size.value_or(Ptr::to(&mut f64::MAX)));
        {
            rt::temp!(t, String16);
            self.m_state.set_double(
                {
                    t.p().construct_from_str(MAX_SCRIPT_CACHE_SIZE.p().cast());
                    t.live()
                },
                self.m_max_script_cache_size as f64,
            );
        }
        {
            rt::object!(String16, t = self.m_debugger.debugger_id_for(self.m_session.context_group_id()).to_string());
            out_debugger_id.assign_move(t);
        }
        if self.enabled() {
            DispatchResponse::success(ret);
            return;
        }
        if !self.m_inspector.client().dyn_can_execute_scripts(self.m_session.context_group_id()) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Script execution is prohibited".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        self.enable_impl();
        DispatchResponse::success(ret);
    }

    pub unsafe fn disable(&self, ret: Ptr<DispatchResponse>) {
        if !self.enabled() {
            DispatchResponse::success(ret);
            return;
        }
        self.m_url_breakpoints.clear();
        {
            rt::temp!(t, String16);
            self.m_state.remove({
                t.p().construct_from_str(BREAKPOINT_HINTS.p().cast());
                t.live()
            });
        }
        {
            rt::temp!(t, String16);
            self.m_state.remove({
                t.p().construct_from_str(INSTRUMENTATION_BREAKPOINTS.p().cast());
                t.live()
            });
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_integer(
                {
                    t.p().construct_from_str(PAUSE_ON_EXCEPTIONS_STATE.p().cast());
                    t.live()
                },
                ExceptionBreakState::NoBreakOnException as i32,
            );
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_integer(
                {
                    t.p().construct_from_str(ASYNC_CALL_STACK_DEPTH.p().cast());
                    t.live()
                },
                0,
            );
        }
        if self.m_breakpoints_active {
            self.m_debugger.set_breakpoints_active(false);
            self.m().m_breakpoints_active = false;
        }
        self.m_blackboxed_positions.clear();
        self.m_blackbox_pattern.reset::<(), (), (), ()>(Ptr::null());
        self.reset_blackboxed_state_cache();
        self.m_skip_list.clear();
        self.m_enter_ranges.clear();
        self.m_scripts.clear();
        self.m_cached_scripts.clear::<5, 5>();
        self.m().m_cached_script_size = 0;
        self.m().m_max_script_cache_size = 0;
        {
            rt::temp!(t, String16);
            self.m_state.set_double(
                {
                    t.p().construct_from_str(MAX_SCRIPT_CACHE_SIZE.p().cast());
                    t.live()
                },
                0.0,
            );
        }
        let begin = self.m_debugger_breakpoint_id_to_breakpoint_id.begin_mut();
        let end = self.m_debugger_breakpoint_id_to_breakpoint_id.end_mut();
        while !eq(begin, end) {
            let it = begin.deref();
            self.m_debugger.remove_breakpoint(it.first);
            begin.inc();
        }
        self.m_breakpoint_id_to_debugger_breakpoint_ids.clear();
        self.m_debugger_breakpoint_id_to_breakpoint_id.clear();
        self.m_wasm_disassemblies.clear();
        self.m_debugger.set_async_call_stack_depth(self.p(), 0);
        self.clear_break_details();
        self.m().m_skip_all_pauses = false;
        self.m().m_skip_all_pauses_from_embedder = false;
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(SKIP_ALL_PAUSES.p().cast());
                    t.live()
                },
                false,
            );
        }
        {
            rt::temp!(t, String16);
            self.m_state.remove({
                t.p().construct_from_str(BLACKBOX_PATTERN.p().cast());
                t.live()
            });
        }
        self.m().m_enable_state = EnableState::Disabled;
        self.m().m_instrumentation_finished = true;
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(DEBUGGER_ENABLED.p().cast());
                    t.live()
                },
                false,
            );
        }
        self.m_debugger.disable();
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn restore(&self) {
        rt::dcheck!(matches!(self.m_enable_state, EnableState::Disabled));
        if {
            rt::temp!(t, String16);
            !self.m_state.boolean_property(
                {
                    t.p().construct_from_str(DEBUGGER_ENABLED.p().cast());
                    t.live()
                },
                false,
            )
        } {
            return;
        }
        if !self.m_inspector.client().dyn_can_execute_scripts(self.m_session.context_group_id()) {
            return;
        }
        self.enable_impl();
        let mut max_script_cache_size: f64 = 0.0;
        {
            rt::temp!(t, String16);
            self.m_state.get_double(
                {
                    t.p().construct_from_str(MAX_SCRIPT_CACHE_SIZE.p().cast());
                    t.live()
                },
                max_script_cache_size.p(),
            );
        }
        self.m().m_max_script_cache_size = saturated_cast::<
            usize,
            _,
            { SATURATE_FAST_OP_IS_SUPPORTED },
            SaturateFastOpF64<usize>,
            DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
        >(max_script_cache_size);
        let mut pause_state = ExceptionBreakState::NoBreakOnException as i32;
        {
            rt::temp!(t, String16);
            self.m_state.get_integer(
                {
                    t.p().construct_from_str(PAUSE_ON_EXCEPTIONS_STATE.p().cast());
                    t.live()
                },
                pause_state.p(),
            );
        }
        self.set_pause_on_exceptions_impl(pause_state);
        self.update_skip_all_pauses();
        let mut async_call_stack_depth: i32 = 0;
        {
            rt::temp!(t, String16);
            self.m_state.get_integer(
                {
                    t.p().construct_from_str(ASYNC_CALL_STACK_DEPTH.p().cast());
                    t.live()
                },
                async_call_stack_depth.p(),
            );
        }
        self.m_debugger.set_async_call_stack_depth(self.p(), async_call_stack_depth);
        rt::scoped!(String16, blackbox_pattern = String16::new());
        if {
            rt::temp!(t, String16);
            self.m_state.get_string(
                {
                    t.p().construct_from_str(BLACKBOX_PATTERN.p().cast());
                    t.live()
                },
                blackbox_pattern.p(),
            )
        } {
            rt::object!(DispatchResponse, t = self.set_blackbox_pattern(blackbox_pattern.p()));
        }
        rt::temp!(t, String16);
        self.m().m_skip_anonymous_scripts = self.m_state.boolean_property(
            {
                t.p().construct_from_str(SKIP_ANONYMOUS_SCRIPTS.p().cast());
                t.live()
            },
            false,
        );
    }

    pub unsafe fn set_breakpoints_active(&self, ret: Ptr<DispatchResponse>, active: bool) {
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(BREAKPOINTS_ACTIVE_WHEN_ENABLED.p().cast());
                    t.live()
                },
                active,
            );
        }
        if !self.enabled() {
            DispatchResponse::success(ret);
            return;
        }
        if self.m_breakpoints_active == active {
            DispatchResponse::success(ret);
            return;
        }
        self.m().m_breakpoints_active = active;
        self.m_debugger.set_breakpoints_active(active);
        if !active && !self.m_break_reason.empty() {
            self.clear_break_details();
            self.m_debugger.set_pause_on_next_call(false, self.m_session.context_group_id());
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_skip_all_pauses(&self, ret: Ptr<DispatchResponse>, skip: bool) {
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(SKIP_ALL_PAUSES.p().cast());
                    t.live()
                },
                skip,
            );
        }
        self.update_skip_all_pauses();
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_skip_all_pauses_for_internal_use(&self, skip: bool) {
        self.m().m_skip_all_pauses_from_embedder = skip;
        self.update_skip_all_pauses();
    }

    pub unsafe fn update_skip_all_pauses(&self) {
        rt::temp!(t, String16);
        self.m().m_skip_all_pauses = self.m_skip_all_pauses_from_embedder
            || self.m_state.boolean_property(
                {
                    t.p().construct_from_str(SKIP_ALL_PAUSES.p().cast());
                    t.live()
                },
                false,
            );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher {
    pub regex: unique_ptr<V8Regex, default_delete<V8Regex>>,
    pub type_: BreakpointType,
    pub selector: Ptr<String16>,
}

impl Matcher {
    #[inline]
    pub unsafe fn destroy(&self) { self.regex.destroy::<(), (), (), ()>(); }

    #[inline]
    pub unsafe fn new(inspector: Ptr<V8InspectorImpl>, type_: BreakpointType, selector: Ptr<String16>) -> Self {
        let this = Self { regex: unique_ptr::new(), type_, selector };
        if type_ == breakpoint_type::BY_URL_REGEX {
            this.regex.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_v8_regex(inspector, selector, true, false)).0,
            ));
        }
        this
    }

    #[inline]
    pub unsafe fn matches(&self, script: Ptr<V8DebuggerScript>) -> bool {
        match self.type_ {
            breakpoint_type::BY_URL => (*script.source_url()).eq(self.selector),
            breakpoint_type::BY_SCRIPT_HASH => (*script.hash()).eq(self.selector),
            breakpoint_type::BY_URL_REGEX => self.regex.match_(script.source_url(), 0, Ptr::null()) != -1,
            breakpoint_type::BY_SCRIPT_ID => (*script.script_id()).eq(self.selector),
            _ => false,
        }
    }
}

impl rt::Destroy for Matcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher) { Matcher::destroy(&*this) }
}

impl V8DebuggerAgentImpl {
    pub unsafe fn set_breakpoint_by_url(
        &self,
        ret: Ptr<DispatchResponse>,
        line_number: i32,
        optional_url: Ptr<OptionalString16>,
        optional_url_regex: Ptr<OptionalString16>,
        optional_script_hash: Ptr<OptionalString16>,
        optional_column_number: optional_2<i32>,
        optional_condition: Ptr<OptionalString16>,
        embedder_breakpoint_id: Ptr<String16>,
        out_breakpoint_id: Ptr<String16>,
        locations: Ptr<unique_ptr<VectorLocation, default_delete<VectorLocation>>>,
    ) {
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        locations.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<VectorLocation, default_delete<VectorLocation>>>(
                VectorLocation::new(),
            ))
            .0,
        ));
        let specified: i32 =
            if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&optional_url.base) {
                1
            } else {
                0
            } + if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
                &optional_url_regex.base,
            ) {
                1
            } else {
                0
            } + if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
                &optional_script_hash.base,
            ) {
                1
            } else {
                0
            };
        if specified != 1 {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Either url or urlRegex or scriptHash must be specified.".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        let mut column_number: i32 = 0;
        if optional_column_number.has_value() {
            column_number = *optional_column_number.value_mut();
            if column_number < 0 {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(c"Incorrect column number".p(), rt::zeroed!(allocator<i8>)))
                            .0,
                    ),
                );
                return;
            }
        }
        let mut type_ = breakpoint_type::BY_URL;
        rt::scoped!(String16, selector = String16::new());
        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&optional_url_regex.base)
        {
            selector.assign(optional_url_regex.value_mut());
            type_ = breakpoint_type::BY_URL_REGEX;
        } else if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&optional_url.base)
        {
            selector.assign(optional_url.value_mut());
            type_ = breakpoint_type::BY_URL;
        } else if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
            &optional_script_hash.base,
        ) {
            selector.assign(optional_script_hash.value_mut());
            type_ = breakpoint_type::BY_SCRIPT_HASH;
        }
        rt::scoped!(BreakpointInfo, breakpoint_info = BreakpointInfo::new());
        breakpoint_info.breakpoint_type = type_;
        breakpoint_info.line_number = line_number;
        breakpoint_info.column_number = optional_column_number;
        breakpoint_info.selector.assign(selector.p());
        rt::object!(String16, mut condition = optional_condition.value_or_string16_move(Ptr::to(&mut rt::scoped(String16::new()).0)));
        breakpoint_info.condition.assign(condition.p());
        let mut breakpoint_id = rt::room!(String16);
        if embedder_breakpoint_id.is_empty() {
            generate_breakpoint_id_string16(breakpoint_id.p(), type_, selector.p(), line_number, column_number);
        } else {
            breakpoint_id = String16::new_copy(embedder_breakpoint_id);
        }
        let _breakpoint_id = rt::guard(breakpoint_id.p());
        if ne(self.m_url_breakpoints.find_mut(breakpoint_id.p()), self.m_url_breakpoints.end_mut()) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Breakpoint at specified location already exists.".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        rt::scoped!(Matcher, matcher = Matcher::new(self.m_inspector, type_, selector.p()));
        rt::scoped!(vector<String16, allocator<String16>>, all_script_ids = vector::<String16, allocator<String16>>::new());
        all_script_ids.reserve_2(self.m_scripts.size());
        let begin = self.m_scripts.begin_mut();
        let end = self.m_scripts.end_mut();
        while !eq(begin, end) {
            let script_iter = begin.deref();
            all_script_ids.push_back_copy_2(script_iter.first.p());
            begin.inc();
        }
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, hint = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new());
        for script_id in rt::each(all_script_ids.begin_mut().__i, all_script_ids.end_mut().__i) {
            rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
            {
                rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
                if !self.get_script_by_id(script_id, no_gc).is_null() {
                    script.assign(*self.m_scripts.at_mut(script_id));
                }
            }
            if !script.to_bool() {
                continue;
            }
            let is_match = matcher.matches(script.deref());
            if !is_match {
                // Check Match First
                continue;
            }
            if !self.enabled() {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Debugger domain disabled during setBreakpoint".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            let mut adjusted_line_number = line_number;
            let mut adjusted_column_number = column_number;
            if hint.to_bool() {
                adjust_breakpoint_location(
                    script.deref(),
                    hint.get(),
                    adjusted_line_number.p(),
                    adjusted_column_number.p(),
                );
            }
            rt::scoped!(unique_ptr<Location, default_delete<Location>>, location = self.set_breakpoint_impl_string16(breakpoint_id.p(), script_id, condition.p(), adjusted_line_number, adjusted_column_number));
            if !self.enabled() {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Debugger domain disabled during setBreakpoint".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            // We need to look up the script again because setBreakpointImpl might have
            // triggered GC
            if location.to_bool() && type_ != breakpoint_type::BY_URL_REGEX {
                let is_active: bool = {
                    rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
                    !self.get_script_by_id(script_id, no_gc).is_null()
                };
                if is_active {
                    hint.assign_move::<(), (), ()>(Ptr::to(
                        &mut rt::scoped(breakpoint_hint(
                            script.deref(),
                            line_number,
                            column_number,
                            location.get_line_number(),
                            location.get_column_number(adjusted_column_number),
                        ))
                        .0,
                    ));
                }
            }
            if location.to_bool() {
                locations.emplace_back_with_arg::<unique_ptr<Location, default_delete<Location>>, _>(location.p());
            }
        }
        if hint.to_bool() {
            let breakpoint_hints: Ptr<DictionaryValue> = {
                let m_state = self.m_state;
                rt::object!(t = String16::construct_from_str(BREAKPOINT_HINTS.p().cast()));
                get_or_create_object(m_state, t)
            };
            breakpoint_hints.set_object(breakpoint_id.p(), unique_ptr::new_move(hint.p()));
        }
        let breakpoint_info_2 = breakpoint_info.p();
        self.m_url_breakpoints.index_copy(breakpoint_id.p()).assign_move(breakpoint_info_2);
        out_breakpoint_id.assign(breakpoint_id.p());
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_breakpoint(
        &self,
        ret: Ptr<DispatchResponse>,
        mut location: unique_ptr<Location, default_delete<Location>>,
        optional_condition: Ptr<OptionalString16>,
        out_breakpoint_id: Ptr<String16>,
        actual_location: Ptr<unique_ptr<Location, default_delete<Location>>>,
    ) {
        let _location = rt::guard(location.p());
        rt::local!(breakpoint_id, String16);
        {
            rt::object!(String16, t = location.get_script_id());
            generate_breakpoint_id_string16(
                breakpoint_id,
                breakpoint_type::BY_SCRIPT_ID,
                t,
                location.get_line_number(),
                location.get_column_number(0),
            );
        }
        let _breakpoint_id = rt::guard(breakpoint_id);
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        if !eq(
            self.m_breakpoint_id_to_debugger_breakpoint_ids.find_mut(breakpoint_id),
            self.m_breakpoint_id_to_debugger_breakpoint_ids.end_mut(),
        ) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Breakpoint at specified location already exists.".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        {
            rt::object!(String16, t = location.get_script_id());
            rt::scoped!(String16, t_2 = String16::new());
            rt::object!(String16, t_3 = optional_condition.value_or_string16_move(t_2.p()));
            rt::scoped!(unique_ptr<Location, default_delete<Location>>, t_4 = self.set_breakpoint_impl_string16(breakpoint_id, t, t_3, location.get_line_number(), location.get_column_number(0)));
            actual_location.assign_move::<(), (), ()>(t_4.p());
        }
        if !actual_location.to_bool() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Could not resolve breakpoint".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        out_breakpoint_id.assign(breakpoint_id);
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_breakpoint_on_function_call(
        &self,
        ret: Ptr<DispatchResponse>,
        function_object_id: Ptr<String16>,
        optional_condition: Ptr<OptionalString16>,
        out_breakpoint_id: Ptr<String16>,
    ) {
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        rt::object!(scope = ObjectScope::construct(self.m_session, function_object_id));
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        if !scope.object().is_function() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Could not find function with given id".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        let function = Local::<Function>::cast(scope.object());
        rt::object!(String16, breakpoint_id = generate_breakpoint_id(breakpoint_type::BREAKPOINT_AT_ENTRY, function));
        if !eq(
            self.m_breakpoint_id_to_debugger_breakpoint_ids.find_mut(breakpoint_id),
            self.m_breakpoint_id_to_debugger_breakpoint_ids.end_mut(),
        ) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Breakpoint at specified location already exists.".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        let condition: Local<String> = {
            let m_isolate = self.m_isolate;
            rt::scoped!(String16, t = String16::new());
            rt::object!(String16, t_2 = optional_condition.value_or_string16_move(t.p()));
            to_v8_string(m_isolate, t_2)
        };
        self.set_breakpoint_impl(breakpoint_id, function, condition);
        out_breakpoint_id.assign(breakpoint_id);
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_instrumentation_breakpoint(
        &self,
        ret: Ptr<DispatchResponse>,
        instrumentation: Ptr<String16>,
        out_breakpoint_id: Ptr<String16>,
    ) {
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        rt::object!(String16, breakpoint_id = generate_instrumentation_breakpoint_id(instrumentation));
        let breakpoints: Ptr<DictionaryValue> = {
            let m_state = self.m_state;
            rt::object!(t = String16::construct_from_str(INSTRUMENTATION_BREAKPOINTS.p().cast()));
            get_or_create_object(m_state, t)
        };
        if !breakpoints.get(breakpoint_id).is_null() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Instrumentation breakpoint is already enabled.".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        breakpoints.set_boolean(breakpoint_id, true);
        out_breakpoint_id.assign(breakpoint_id);
        DispatchResponse::success(ret);
    }

    pub unsafe fn remove_breakpoint(&self, ret: Ptr<DispatchResponse>, breakpoint_id: Ptr<String16>) {
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        let mut type_: BreakpointType = 0;
        rt::scoped!(String16, selector = String16::new());
        let url_breakpoint = self.m_url_breakpoints.find_mut(breakpoint_id);
        if ne(url_breakpoint, self.m_url_breakpoints.end_mut()) {
            type_ = url_breakpoint.arrow().second.breakpoint_type;
            selector.assign(url_breakpoint.arrow().second.selector.p());
            self.m_url_breakpoints.erase_tree_iterator(url_breakpoint);
        } else {
            if !parse_breakpoint_id(breakpoint_id, type_.p(), selector.p(), Ptr::null(), Ptr::null()) {
                DispatchResponse::success(ret);
                return;
            }
            if type_ == breakpoint_type::INSTRUMENTATION_BREAKPOINT {
                let breakpoints: Ptr<DictionaryValue> = {
                    rt::temp!(t, String16);
                    self.m_state.get_object({
                        t.p().construct_from_str(INSTRUMENTATION_BREAKPOINTS.p().cast());
                        t.live()
                    })
                };
                if !breakpoints.is_null() {
                    breakpoints.remove(breakpoint_id);
                }
            }
        }
        rt::scoped!(Matcher, matcher = Matcher::new(self.m_inspector, type_, selector.p()));
        let breakpoint_hints: Ptr<DictionaryValue> = {
            rt::temp!(t, String16);
            self.m_state.get_object({
                t.p().construct_from_str(BREAKPOINT_HINTS.p().cast());
                t.live()
            })
        };
        if !breakpoint_hints.is_null() {
            breakpoint_hints.remove(breakpoint_id);
        }
        // Get a list of scripts to remove breakpoints.
        // TODO(duongn): we can do better here if from breakpoint id we can tell it is
        // not Wasm breakpoint.
        rt::scoped!(vector<String16, allocator<String16>>, all_script_ids = vector::<String16, allocator<String16>>::new());
        all_script_ids.reserve_2(self.m_scripts.size());
        let begin = self.m_scripts.begin_mut();
        let end = self.m_scripts.end_mut();
        while !eq(begin, end) {
            let script_iter = begin.deref();
            all_script_ids.push_back_copy_2(script_iter.first.p());
            begin.inc();
        }
        let is_instrumentation = type_ == breakpoint_type::INSTRUMENTATION_BREAKPOINT;
        rt::scoped!(VectorV8DebuggerScriptSharedPtr, scripts = VectorV8DebuggerScriptSharedPtr::new());
        for script_id in rt::each(all_script_ids.begin_mut().__i, all_script_ids.end_mut().__i) {
            rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
            {
                rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
                if !self.get_script_by_id(script_id, no_gc).is_null() {
                    script.assign(*self.m_scripts.at_mut(script_id));
                }
            }
            if !script.to_bool() {
                continue;
            }
            let is_match = matcher.matches(script.deref());
            if !is_match && !is_instrumentation {
                // Check Match First
                continue;
            }
            if !self.enabled() {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Debugger domain disabled during removeBreakpoint".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            if matches!(script.get_language(), V8DebuggerScriptLanguage::WebAssembly) {
                scripts.push_back_copy_7(script.p());
            }
        }
        self.remove_breakpoint_impl(breakpoint_id, scripts.p());
        DispatchResponse::success(ret);
    }

    pub unsafe fn remove_breakpoint_impl(
        &self,
        breakpoint_id: Ptr<String16>,
        scripts: Ptr<VectorV8DebuggerScriptSharedPtr>,
    ) {
        rt::dcheck!(self.enabled());
        let debugger_breakpoint_ids_iterator = self.m_breakpoint_id_to_debugger_breakpoint_ids.find_mut(breakpoint_id);
        if eq(debugger_breakpoint_ids_iterator, self.m_breakpoint_id_to_debugger_breakpoint_ids.end_mut()) {
            return;
        }
        let range = debugger_breakpoint_ids_iterator.second.p();
        for id in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            for script in rt::each(scripts.begin().__i, scripts.end().__i) {
                script.remove_wasm_breakpoint(*id);
            }
            self.m_debugger.remove_breakpoint(*id);
            self.m_debugger_breakpoint_id_to_breakpoint_id.erase_value_2(id);
        }
        self.m_breakpoint_id_to_debugger_breakpoint_ids.erase_value_3(breakpoint_id);
    }

    pub unsafe fn get_possible_breakpoints(
        &self,
        ret: Ptr<DispatchResponse>,
        mut start: unique_ptr<Location, default_delete<Location>>,
        mut end: unique_ptr<Location, default_delete<Location>>,
        restrict_to_function: optional_2<bool>,
        locations: Ptr<unique_ptr<VectorBreakLocation, default_delete<VectorBreakLocation>>>,
    ) {
        let _start = rt::guard(start.p());
        let _end = rt::guard(end.p());
        rt::object!(String16, mut script_id = start.get_script_id());
        if start.get_line_number() < 0 || start.get_column_number(0) < 0 {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"start.lineNumber and start.columnNumber should be >= 0".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        rt::local!(
            v8_start = interface_types::Location::construct_with_line_number(
                start.get_line_number(),
                start.get_column_number(0)
            )
        );
        rt::local!(v8_end = interface_types::Location::construct());
        if end.to_bool() {
            if {
                rt::object!(String16, t = end.get_script_id());
                (*t).ne(script_id.p())
            } {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Locations should contain the same scriptId".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            let line = end.get_line_number();
            let column = end.get_column_number(0);
            if line < 0 || column < 0 {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"end.lineNumber and end.columnNumber should be >= 0".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            rt::local!(t = interface_types::Location::construct_with_line_number(line, column));
            *v8_end.m() = *t;
        }
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !self.get_script_by_id(script_id.p(), no_gc).is_null() {
                script.assign(*self.m_scripts.at_mut(script_id.p()));
            }
        }
        if !script.to_bool() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(&mut rt::scoped(string::with_value(c"Script not found".p(), rt::zeroed!(allocator<i8>))).0),
            );
            return;
        }
        rt::scoped!(vector<BreakLocation, allocator<BreakLocation>>, v8_locations = vector::<BreakLocation, allocator<BreakLocation>>::new());
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.m_isolate));
            let context_id = script.execution_context_id();
            rt::scoped!(shared_ptr<InspectedContext>, inspected = self.m_inspector.get_context(context_id));
            if !inspected.to_bool() {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Cannot retrive script context".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            rt::object!(context_scope = ContextScope::construct(inspected.context()));
            rt::object!(
                microtasks = MicrotasksScope::construct(inspected.context(), MicrotasksScopeType::DoNotRunMicrotasks)
            );
            rt::object!(try_catch = TryCatch::construct(self.m_isolate));
            script.get_possible_breakpoints(
                v8_start,
                v8_end,
                restrict_to_function.value_or(Ptr::to(&mut false)),
                v8_locations.p(),
            );
        }
        locations.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<VectorBreakLocation, default_delete<VectorBreakLocation>>>(
                VectorBreakLocation::new(),
            ))
            .0,
        ));
        // TODO(1106269): Return an error instead of capping the number of
        // breakpoints.
        let num_breakpoints_to_send = v8_locations.size().min(MAX_NUM_BREAKPOINTS);
        for i in 0..num_breakpoints_to_send {
            rt::scoped!(unique_ptr<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>>, break_location = Ptr::to(&mut rt::scoped(Debugger::BreakLocation::create()).0).set_script_id(script_id.p()).set_line_number(v8_locations.index_mut(i).get_line_number()).set_column_number(v8_locations.index_mut(i).get_column_number()).build());
            if !matches!(v8_locations.index_mut(i).type_(), BreakLocationType::CommonBreakLocation) {
                rt::temp!(t, String16);
                break_location.set_type({
                    break_location_type(t.p(), v8_locations.index_mut(i).type_());
                    t.live()
                });
            }
            locations.emplace_back_with_arg::<unique_ptr<Debugger::BreakLocation, default_delete<Debugger::BreakLocation>>, _>(break_location.p());
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn continue_to_location(
        &self,
        ret: Ptr<DispatchResponse>,
        mut location: unique_ptr<Location, default_delete<Location>>,
        target_call_frames: Ptr<OptionalString16>,
    ) {
        let _location = rt::guard(location.p());
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        if !self.is_paused() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_PAUSED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if {
                rt::object!(String16, t = location.get_script_id());
                !self.get_script_by_id(t, no_gc).is_null()
            } {
                rt::object!(String16, t = location.get_script_id());
                script.assign(*self.m_scripts.at_mut(t));
            }
        }
        if !script.to_bool() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Cannot continue to specified location".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        let context_id = script.execution_context_id();
        rt::scoped!(shared_ptr<InspectedContext>, inspected = self.m_inspector.get_context(context_id));
        if !inspected.to_bool() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Cannot continue to specified location".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        self.m_skip_list.clear();
        let _handle_scope = rt::scoped(HandleScope::new(self.m_isolate));
        rt::object!(context_scope = ContextScope::construct(inspected.context()));
        let was_instrumentation_finished = self.m_instrumentation_finished;
        self.m().m_instrumentation_finished = true;
        {
            rt::temp!(t, String16);
            self.m_debugger.continue_to_location(
                ret,
                self.m_session.context_group_id(),
                script.get(),
                unique_ptr::new_move(location.p()),
                {
                    target_call_frames.value_or_str(t.p(), ANY.p());
                    t.live()
                },
            );
        }
        let _response = rt::guard(ret);
        if !ret.is_success() {
            self.m().m_instrumentation_finished = was_instrumentation_finished;
        }
        core::mem::forget(_response);
    }

    pub unsafe fn get_stack_trace(
        &self,
        ret: Ptr<DispatchResponse>,
        mut in_stack_trace_id: unique_ptr<StackTraceId, default_delete<StackTraceId>>,
        out_stack_trace: Ptr<unique_ptr<StackTrace, default_delete<StackTrace>>>,
    ) {
        let _in_stack_trace_id = rt::guard(in_stack_trace_id.p());
        let mut is_ok = false;
        let id: isize = {
            rt::object!(String16, t = in_stack_trace_id.get_id());
            t.to_integer64(is_ok.p())
        };
        if !is_ok {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Invalid stack trace id".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        let debugger_id: V8DebuggerId = if in_stack_trace_id.has_debugger_id() {
            let t = rt::room!(V8DebuggerId);
            rt::temp!(t_2, String16);
            rt::object!(
                String16,
                t_3 = in_stack_trace_id.get_debugger_id({
                    *t_2.p().m() = String16::new();
                    t_2.live()
                })
            );
            t.construct_from_string16(t_3);
            t
        } else {
            self.m_debugger.debugger_id_for(self.m_session.context_group_id())
        };
        if !debugger_id.is_valid() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Invalid stack trace id".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        rt::local!(v8_stack_trace_id = V8StackTraceId::construct_with_id(id as usize, debugger_id.pair()));
        if v8_stack_trace_id.is_invalid() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Invalid stack trace id".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        rt::scoped!(
            shared_ptr<AsyncStackTrace>,
            stack = self.m_debugger.stack_trace_for(self.m_session.context_group_id(), v8_stack_trace_id)
        );
        if !stack.to_bool() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Stack trace with given id is not found".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        out_stack_trace.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(
                stack.build_inspector_object(self.m_debugger, self.m_debugger.max_async_call_chain_depth()),
            )
            .0,
        ));
        DispatchResponse::success(ret);
    }

    pub unsafe fn is_function_blackboxed(
        &self,
        script_id: Ptr<String16>,
        start: Ptr<interface_types::Location>,
        end: Ptr<interface_types::Location>,
    ) -> bool {
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !self.get_script_by_id(script_id, no_gc).is_null() {
                script.assign(*self.m_scripts.at_mut(script_id));
            }
        }
        if !script.to_bool() {
            // Unknown scripts are blackboxed.
            return true;
        }
        let script_source_url = script.source_url();
        if self.m_blackbox_pattern.to_bool()
            && !script_source_url.is_empty()
            && self.m_blackbox_pattern.match_(script_source_url, 0, Ptr::null()) != -1
        {
            return true;
        }
        if self.m_skip_anonymous_scripts && script_source_url.is_empty() {
            return true;
        }
        if !self.m_blackboxed_execution_contexts.empty() {
            let context_id = script.execution_context_id();
            rt::scoped!(shared_ptr<InspectedContext>, inspected = self.m_inspector.get_context(context_id));
            if inspected.to_bool() && {
                rt::object!(String16, t = inspected.unique_id().to_string());
                self.m_blackboxed_execution_contexts.count(t) > 0
            } {
                return true;
            }
        }
        let it_blackboxed_positions = self.m_blackboxed_positions.find_mut(script_id);
        if eq(it_blackboxed_positions, self.m_blackboxed_positions.end_mut()) {
            return false;
        }
        is_within_one_range(it_blackboxed_positions.second.p(), start, end)
    }

    pub unsafe fn should_be_skipped(&self, script_id: Ptr<String16>, line: i32, column: i32) -> bool {
        if self.m_skip_list.empty() {
            return false;
        }
        let it = self.m_skip_list.find_mut(script_id);
        if eq(it, self.m_skip_list.end_mut()) {
            return false;
        }
        let ranges = it.second.p();
        // DCHECK(!ranges.empty());
        let location = make_pair::<Ptr<i32>, Ptr<i32>, _, _, i32, i32>(line, column);
        let it_lower_bound = lower_bound_with_comp::<
            _,
            _,
            Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>,
        >(ranges.begin(), ranges.end(), location.p(), Some(position_comparator_plain));
        let mut should_skip = false;
        if !eq_wrap_iter(it_lower_bound, ranges.end()) {
            // Skip lists are defined as pairs of locations that specify the
            // start and the end of ranges to skip: [ranges[0], ranges[1], ..], where
            // locations in [ranges[0], ranges[1]) should be skipped, i.e.
            // [(lineStart, columnStart), (lineEnd, columnEnd)).
            let is_same_as_lower_bound = eq_2(location, *it_lower_bound.deref());
            let is_uneven_index = sub_wrap_iter(it_lower_bound, ranges.begin()) % 2 != 0;
            should_skip = is_same_as_lower_bound ^ is_uneven_index;
        }
        should_skip
    }

    pub unsafe fn should_enter_function(
        &self,
        script_id: Ptr<String16>,
        start: Ptr<interface_types::Location>,
        end: Ptr<interface_types::Location>,
    ) -> bool {
        let it = self.m_enter_ranges.find_mut(script_id);
        !eq(it, self.m_enter_ranges.end_mut()) && is_within_one_range(it.second.p(), start, end)
    }

    pub unsafe fn accepts_pause(&self, is_oom_break: bool) -> bool {
        self.enabled() && (is_oom_break || !self.m_skip_all_pauses)
    }

    pub unsafe fn set_breakpoint_impl_string16(
        &self,
        breakpoint_id: Ptr<String16>,
        script_id: Ptr<String16>,
        condition: Ptr<String16>,
        line_number: i32,
        column_number: i32,
    ) -> unique_ptr<Location, default_delete<Location>> {
        let _handles = rt::scoped(HandleScope::new(self.m_isolate));
        rt::dcheck!(self.enabled());
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !self.get_script_by_id(script_id, no_gc).is_null() {
                script.assign(*self.m_scripts.at_mut(script_id));
            }
        }
        if !script.to_bool() || script.had_compile_error() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let mut debugger_breakpoint_id: i32 = 0;
        rt::local!(location = interface_types::Location::construct_with_line_number(line_number, column_number));
        let context_id = script.execution_context_id();
        rt::scoped!(shared_ptr<InspectedContext>, inspected = self.m_inspector.get_context(context_id));
        if !inspected.to_bool() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        {
            rt::object!(context_scope = ContextScope::construct(inspected.context()));
            rt::object!(try_catch = TryCatch::construct(self.m_isolate));
            if !script.set_breakpoint(condition, location, debugger_breakpoint_id.p()) {
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
        }
        self.m_debugger_breakpoint_id_to_breakpoint_id.index_copy(debugger_breakpoint_id.p()).assign(breakpoint_id);
        self.m_breakpoint_id_to_debugger_breakpoint_ids
            .index_copy(breakpoint_id)
            .push_back_copy(debugger_breakpoint_id);
        Ptr::to(&mut rt::scoped(Location::create()).0)
            .set_script_id(script_id)
            .set_line_number(location.get_line_number())
            .set_column_number(location.get_column_number())
            .build()
    }

    pub unsafe fn set_breakpoint_impl(
        &self,
        breakpoint_id: Ptr<String16>,
        function: Local<Function>,
        condition: Local<String>,
    ) {
        let mut debugger_breakpoint_id: i32 = 0;
        if !set_function_breakpoint(function, condition, debugger_breakpoint_id.p()) {
            return;
        }
        self.m_debugger_breakpoint_id_to_breakpoint_id.index_copy(debugger_breakpoint_id.p()).assign(breakpoint_id);
        self.m_breakpoint_id_to_debugger_breakpoint_ids
            .index_copy(breakpoint_id)
            .push_back_copy(debugger_breakpoint_id);
    }

    pub unsafe fn search_in_content(
        &self,
        ret: Ptr<DispatchResponse>,
        script_id: Ptr<String16>,
        query: Ptr<String16>,
        optional_case_sensitive: optional_2<bool>,
        optional_is_regex: optional_2<bool>,
        results: Ptr<unique_ptr<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>>>,
    ) {
        let _handles = rt::scoped(HandleScope::new(self.m_isolate));
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !self.get_script_by_id(script_id, no_gc).is_null() {
                script.assign(*self.m_scripts.at_mut(script_id));
            }
        }
        if !script.to_bool() {
            {
                rt::object!(string, t = script_id.utf8());
                rt::object!(string, t_2 = add_str(c"No script for id: ".p(), t));
                DispatchResponse::server_error(ret, t_2);
            }
            return;
        }
        {
            let mut t = false;
            let mut t_2 = false;
            let m_inspector = self.m_inspector;
            rt::object!(String16, t_4 = script.source(0, (2147483647u32 * 2 + 1) as usize));
            rt::object!(
                VectorSearchMatch_2,
                t_3 = search_in_text_by_lines_impl(
                    m_inspector,
                    t_4,
                    query,
                    optional_case_sensitive.value_or(t.p()),
                    optional_is_regex.value_or(t_2.p())
                )
            );
            rt::scoped!(unique_ptr<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>>, t_5 = make_unique::<_, unique_ptr<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>>>(VectorSearchMatch_2::new_move(t_3)));
            results.assign_move::<(), (), ()>(t_5.p());
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_script_source(
        &self,
        ret: Ptr<DispatchResponse>,
        script_id: Ptr<String16>,
        new_content: Ptr<String16>,
        dry_run: optional_2<bool>,
        allow_top_frame_editing: optional_2<bool>,
        new_call_frames: Ptr<unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>>,
        stack_changed: Ptr<optional_2<bool>>,
        async_stack_trace: Ptr<unique_ptr<StackTrace, default_delete<StackTrace>>>,
        async_stack_trace_id: Ptr<unique_ptr<StackTraceId, default_delete<StackTraceId>>>,
        status: Ptr<String16>,
        opt_out_compile_error: Ptr<unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>>,
    ) {
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        DispatchResponse::server_error(
            ret,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"setScriptSource functionality no longer available".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
    }

    pub unsafe fn restart_frame(
        &self,
        ret: Ptr<DispatchResponse>,
        call_frame_id: Ptr<String16>,
        mode: Ptr<OptionalString16>,
        new_call_frames: Ptr<unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>>,
        async_stack_trace: Ptr<unique_ptr<StackTrace, default_delete<StackTrace>>>,
        async_stack_trace_id: Ptr<unique_ptr<StackTraceId, default_delete<StackTraceId>>>,
    ) {
        if !self.is_paused() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_PAUSED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        if !__optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&mode.base) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Restarting frame without 'mode' not supported".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        if {
            rt::temp!(t, String16);
            (*mode.value_mut()).ne({
                t.p().construct_from_str(*STEP_INTO.p());
                t.live()
            })
        } {
            DispatchResponse::invalid_params(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"'StepInto' is the only valid mode".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        rt::object!(scope = CallFrameScope::construct(self.m_session, call_frame_id));
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        let call_frame_ordinal = scope.frame_ordinal() as i32;
        if !self.m_debugger.restart_frame(self.m_session.context_group_id(), call_frame_ordinal) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Restarting frame failed".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        self.m_skip_list.clear();
        {
            rt::temp!(t, String16);
            self.m_session.release_object_group_string16({
                t.p().construct_from_str(BACKTRACE_OBJECT_GROUP.p().cast());
                t.live()
            });
        }
        self.m().m_instrumentation_finished = true;
        self.m_debugger.continue_program(self.m_session.context_group_id(), false);
        new_call_frames.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>>(
                VectorCallFrame::new(),
            ))
            .0,
        ));
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_script_source(
        &self,
        ret: Ptr<DispatchResponse>,
        script_id: Ptr<String16>,
        script_source: Ptr<String16>,
        bytecode: Ptr<OptionalBinary>,
    ) {
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !self.get_script_by_id(script_id, no_gc).is_null() {
                script.assign(*self.m_scripts.at_mut(script_id));
            }
        }
        if !script.to_bool() {
            let cached_script_it = find_if::<_, _, 5>(
                self.m_cached_scripts.begin_mut::<5>(),
                self.m_cached_scripts.end_mut::<5>(),
                move |cached_script: Ptr<CachedScript>| cached_script.script_id.eq(script_id),
            );
            if !crate::lib::deque::eq(cached_script_it, self.m_cached_scripts.end_mut::<5>()) {
                script_source.assign(cached_script_it.source.p());
                bytecode.assign_value(Ptr::to(
                    &mut rt::scoped(Binary::from_span(span::from_value_vector_ref(cached_script_it.bytecode.p()))).0,
                ));
                DispatchResponse::success(ret);
                return;
            }
            {
                rt::object!(string, t = script_id.utf8());
                rt::object!(string, t_2 = add_str(c"No script for id: ".p(), t));
                DispatchResponse::server_error(ret, t_2);
            }
            return;
        }
        {
            rt::object!(String16, t = script.source(0, (2147483647u32 * 2 + 1) as usize));
            script_source.assign_move(t);
        }
        rt::scoped!(vector<u8, allocator<u8>>, bytecode_bytes = vector::<u8, allocator<u8>>::new());
        if {
            rt::object!(Maybe<vector<u8, allocator<u8>>>, t = script.get_wasm_bytecode(WASM_BYTECODE_MAX_LENGTH));
            t.move_to(bytecode_bytes.p())
        } {
            if bytecode_bytes.empty() {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            WASM_BYTECODE_EXCEEDS_TRANSFER_LIMIT.p().cast(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            bytecode.assign_value(Ptr::to(
                &mut rt::scoped(Binary::from_bytes(Ptr::to(&mut rt::scoped(vector::new_move(bytecode_bytes.p())).0))).0,
            ));
        }
        DispatchResponse::success(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblyChunk {
    pub lines: vector<String16, allocator<String16>>,
    pub line_offsets: vector<i32, allocator<i32>>,
}

impl DisassemblyChunk {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.line_offsets.destroy();
        self.lines.destroy_2();
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { lines: vector::new(), line_offsets: vector::new() } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { lines: vector::new_move(other.lines.p()), line_offsets: vector::new_move(other.line_offsets.p()) }
    }

    #[inline]
    pub unsafe fn reserve(&self, size: usize) {
        self.lines.reserve_2(size);
        self.line_offsets.reserve(size);
    }
}

impl rt::Destroy for DisassemblyChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisassemblyChunk) { DisassemblyChunk::destroy(&*this) }
}

rt::forward!(DisassemblyChunk as New: new() -> Self = Self::new);
rt::forward!(DisassemblyChunk as NewWithZone<Ptr<DisassemblyChunk>, false, (), (), (), false>: new(other: Ptr<DisassemblyChunk>) -> Self = Self::new_move);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblyCollectorImpl {
    pub base: DisassemblyCollector,
    pub writing_chunk_index: usize,
    pub reading_chunk_index: usize,
    pub total_number_of_lines: usize,
    pub chunks: vector<DisassemblyChunk, allocator<DisassemblyChunk>>,
}

rt::derives!(DisassemblyCollectorImpl, base: DisassemblyCollector);

impl DisassemblyCollectorImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.chunks.destroy_2(); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: DisassemblyCollector::new(),
            writing_chunk_index: 0,
            reading_chunk_index: 0,
            total_number_of_lines: 0,
            chunks: vector::new(),
        };
        this.vptr = Ptr::new(rt::table!(DISASSEMBLY_COLLECTOR_IMPL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn reserve_line_count(&self, count: usize) {
        if count == 0 {
            return;
        }
        let num_chunks = count.wrapping_add(Self::LINES_PER_CHUNK).wrapping_sub(1) / Self::LINES_PER_CHUNK;
        self.chunks.resize_usize_2(num_chunks);
        for i in 0..num_chunks.wrapping_sub(1) {
            self.chunks.index_mut(i).reserve(Self::LINES_PER_CHUNK);
        }
        let last = num_chunks.wrapping_sub(1);
        let mut last_size = count % Self::LINES_PER_CHUNK;
        if last_size == 0 {
            last_size = Self::LINES_PER_CHUNK;
        }
        self.chunks.index_mut(last).reserve(last_size);
    }

    #[inline]
    pub unsafe fn add_line(&self, mut src: Ptr<i8>, mut length: usize, bytecode_offset: u32) {
        self.chunks.index_mut(self.writing_chunk_index).lines.emplace_back_string16(src.p(), length.p());
        self.chunks.index_mut(self.writing_chunk_index).line_offsets.push_back_move(bytecode_offset as i32);
        if self.chunks.index_mut(self.writing_chunk_index).lines.size() == Self::LINES_PER_CHUNK {
            self.m().writing_chunk_index = self.writing_chunk_index.wrapping_add(1);
        }
        self.m().total_number_of_lines = self.total_number_of_lines.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn total_number_of_lines(&self) -> usize { self.total_number_of_lines }

    #[inline]
    pub unsafe fn has_next_chunk(&self) -> bool { self.reading_chunk_index < self.chunks.size() }

    #[inline]
    pub unsafe fn next_chunk(&self, ret: Ptr<DisassemblyChunk>) {
        *ret.m() = DisassemblyChunk::new_move(self.chunks.index_mut({
            let v = self.reading_chunk_index;
            self.m().reading_chunk_index = v.wrapping_add(1);
            v
        }));
    }

    /// For a large Ritz module, the average is about 50 chars per line,
    /// so (with 2-byte String16 chars) this should give approximately 20 MB
    /// per chunk.
    pub const LINES_PER_CHUNK: usize = 200_000;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblyCollectorImplVtable {
    pub reserve_line_count: unsafe fn(*mut DisassemblyCollectorImpl, usize),
    pub add_line: unsafe fn(*mut DisassemblyCollectorImpl, *const i8, usize, u32),
}

pub static DISASSEMBLY_COLLECTOR_IMPL_VTABLE: rt::Const<(rt::VTable<DisassemblyCollectorImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DisassemblyCollectorImplVtable {
            reserve_line_count: |p0, p1| unsafe { (*p0).reserve_line_count(p1) },
            add_line: |p0, p1, p2, p3| unsafe { (*p0).add_line(Ptr::new(p1), p2, p3) },
        },
    },));

impl V8DebuggerAgentImpl {
    pub unsafe fn disassemble_wasm_module(
        &self,
        ret: Ptr<DispatchResponse>,
        in_script_id: Ptr<String16>,
        out_stream_id: Ptr<OptionalString16>,
        out_total_number_of_lines: Ptr<i32>,
        out_function_body_offsets: Ptr<UniquePtrI32VectorDefaultDelete>,
        out_chunk: Ptr<unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>>,
    ) {
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !self.get_script_by_id(in_script_id, no_gc).is_null() {
                script.assign(*self.m_scripts.at_mut(in_script_id));
            }
        }
        rt::scoped!(unique_ptr<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>>, collector = make_unique::<_, unique_ptr<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>>>(DisassemblyCollectorImpl::new()));
        rt::scoped!(vector<i32, allocator<i32>>, function_body_offsets = vector::<i32, allocator<i32>>::new());
        if script.to_bool() {
            if !matches!(script.get_language(), V8DebuggerScriptLanguage::WebAssembly) {
                {
                    rt::object!(string, t = in_script_id.utf8());
                    rt::object!(string, t_2 = add_str(c"Script with id ".p(), t));
                    rt::object!(string, t_3 = add_string(t_2, c" is not WebAssembly".p()));
                    DispatchResponse::invalid_params(ret, t_3);
                }
                return;
            }
            script.disassemble(collector.get().cast(), function_body_offsets.p());
        } else {
            let cached_script_it = find_if::<_, _, 5>(
                self.m_cached_scripts.begin_mut::<5>(),
                self.m_cached_scripts.end_mut::<5>(),
                move |cached_script: Ptr<CachedScript>| cached_script.script_id.eq(in_script_id),
            );
            if crate::lib::deque::eq(cached_script_it, self.m_cached_scripts.end_mut::<5>()) {
                {
                    rt::object!(string, t = in_script_id.utf8());
                    rt::object!(string, t_2 = add_str(c"No script for id: ".p(), t));
                    DispatchResponse::invalid_params(ret, t_2);
                }
                return;
            }
            disassemble(
                vector_of(cached_script_it.bytecode.p()).to_vector(),
                collector.get().cast(),
                function_body_offsets.p(),
            );
        }
        *out_total_number_of_lines.m() = collector.total_number_of_lines() as i32;
        out_function_body_offsets.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique::<_, UniquePtrI32VectorDefaultDelete>(vector::new_move(
                function_body_offsets.p(),
            )))
            .0,
        ));
        // Even an empty module would disassemble to "(module)", never to zero lines.
        // DCHECK(collector->has_next_chunk());
        rt::object!(DisassemblyChunk, mut chunk = collector.next_chunk());
        out_chunk.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(
                Ptr::to(&mut rt::scoped(WasmDisassemblyChunk::create()).0)
                    .set_bytecode_offsets(make_unique(vector::new_move(chunk.line_offsets.p())))
                    .set_lines(make_unique(vector::new_move(chunk.lines.p())))
                    .build(),
            )
            .0,
        ));
        if collector.has_next_chunk() {
            rt::local!(stream_id, String16);
            let v = self.m_next_wasm_disassembly_stream_id;
            self.m().m_next_wasm_disassembly_stream_id = v.wrapping_add(1);
            String16::from_integer_usize(stream_id, v);
            let _stream_id = rt::guard(stream_id);
            out_stream_id.assign_value(stream_id);
            let collector_2 = collector.p();
            self.m_wasm_disassemblies.index_copy(stream_id).assign_move::<(), (), ()>(collector_2);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn next_wasm_disassembly_chunk(
        &self,
        ret: Ptr<DispatchResponse>,
        in_stream_id: Ptr<String16>,
        out_chunk: Ptr<unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>>,
    ) {
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        let it = self.m_wasm_disassemblies.find_mut(in_stream_id);
        if map::eq(it, self.m_wasm_disassemblies.end_mut()) {
            {
                rt::object!(string, t = in_stream_id.utf8());
                rt::object!(string, t_2 = add_str(c"No chunks available for stream ".p(), t));
                DispatchResponse::invalid_params(ret, t_2);
            }
            return;
        }
        if it.arrow().second.has_next_chunk() {
            rt::object!(DisassemblyChunk, mut chunk = it.arrow().second.next_chunk());
            out_chunk.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(
                    Ptr::to(&mut rt::scoped(WasmDisassemblyChunk::create()).0)
                        .set_bytecode_offsets(make_unique(vector::new_move(chunk.line_offsets.p())))
                        .set_lines(make_unique(vector::new_move(chunk.lines.p())))
                        .build(),
                )
                .0,
            ));
        } else {
            out_chunk.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(
                    Ptr::to(&mut rt::scoped(WasmDisassemblyChunk::create()).0)
                        .set_bytecode_offsets(make_unique(vector::<i32, allocator<i32>>::new()))
                        .set_lines(make_unique(vector::<String16, allocator<String16>>::new()))
                        .build(),
                )
                .0,
            ));
            self.m_wasm_disassemblies.erase_tree_iterator(it);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_wasm_bytecode(
        &self,
        ret: Ptr<DispatchResponse>,
        script_id: Ptr<String16>,
        bytecode: Ptr<Binary>,
    ) {
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !self.get_script_by_id(script_id, no_gc).is_null() {
                script.assign(*self.m_scripts.at_mut(script_id));
            }
        }
        if !script.to_bool() {
            {
                rt::object!(string, t = script_id.utf8());
                rt::object!(string, t_2 = add_str(c"No script for id: ".p(), t));
                DispatchResponse::server_error(ret, t_2);
            }
            return;
        }
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::<u8, allocator<u8>>::new());
        if {
            rt::object!(Maybe<vector<u8, allocator<u8>>>, t = script.get_wasm_bytecode(WASM_BYTECODE_MAX_LENGTH));
            !t.move_to(bytes.p())
        } {
            {
                rt::object!(string, t = script_id.utf8());
                rt::object!(string, t_2 = add_str(c"Script with id ".p(), t));
                rt::object!(string, t_3 = add_string(t_2, c" is not WebAssembly".p()));
                DispatchResponse::server_error(ret, t_3);
            }
            return;
        }
        if bytes.empty() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        WASM_BYTECODE_EXCEEDS_TRANSFER_LIMIT.p().cast(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        bytecode.assign_move(Ptr::to(
            &mut rt::scoped(Binary::from_bytes(Ptr::to(&mut rt::scoped(vector::new_move(bytes.p())).0))).0,
        ));
        DispatchResponse::success(ret);
    }

    pub unsafe fn push_break_details(
        &self,
        break_reason: Ptr<String16>,
        mut break_aux_data: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        let _break_aux_data = rt::guard(break_aux_data.p());
        rt::object!(
            PairString16,
            t = make_pair_2::<
                Ptr<String16>,
                unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
                String16,
                unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
                Ptr<String16>,
            >(break_reason, break_aux_data.p())
        );
        self.m_break_reason.push_back_move_2(t);
    }

    pub unsafe fn pop_break_details(&self) {
        if self.m_break_reason.empty() {
            return;
        }
        self.m_break_reason.pop_back_2();
    }

    pub unsafe fn clear_break_details(&self) {
        rt::scoped!(vector<PairString16, allocator<PairString16>>, empty_break_reason = vector::<PairString16, allocator<PairString16>>::new());
        self.m_break_reason.swap(empty_break_reason.p());
    }

    pub unsafe fn schedule_pause_on_next_statement(
        &self,
        break_reason: Ptr<String16>,
        mut data: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        let _data = rt::guard(data.p());
        if self.is_paused() || !self.accepts_pause(false) || !self.m_breakpoints_active {
            return;
        }
        if self.m_break_reason.empty() {
            self.m_debugger.set_pause_on_next_call(true, self.m_session.context_group_id());
        }
        self.push_break_details(break_reason, unique_ptr::new_move(data.p()));
    }

    pub unsafe fn cancel_pause_on_next_statement(&self) {
        if self.is_paused() || !self.accepts_pause(false) || !self.m_breakpoints_active {
            return;
        }
        if self.m_break_reason.size() == 1 {
            self.m_debugger.set_pause_on_next_call(false, self.m_session.context_group_id());
        }
        self.pop_break_details();
    }

    pub unsafe fn pause(&self, ret: Ptr<DispatchResponse>) {
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        if self.m_debugger.is_in_instrumentation_pause() {
            // If we are inside an instrumentation pause, remember the pause request
            // so that we can enter the requested pause once we are done
            // with the instrumentation.
            self.m_debugger.request_pause_after_instrumentation();
        } else if self.is_paused() {
            // Ignore the pause request if we are already paused.
            DispatchResponse::success(ret);
            return;
        } else if self.m_debugger.can_break_program() {
            self.m_debugger.interrupt_and_break(self.m_session.context_group_id());
        } else {
            {
                rt::object!(t = String16::construct_from_str(*OTHER.p()));
                self.push_break_details(t, unique_ptr::from_ptrrtcvoid(Ptr::null()));
            }
            self.m_debugger.set_pause_on_next_call(true, self.m_session.context_group_id());
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn resume(&self, ret: Ptr<DispatchResponse>, terminate_on_resume: optional_2<bool>) {
        if !self.is_paused() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_PAUSED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        if terminate_on_resume.value_or(Ptr::to(&mut false))
            && !matches!(self.m_session.client_trust_level(), ClientTrustLevel::FullyTrusted)
        {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"`terminateOnResume` is not allowed for untrusted clients".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        self.m_skip_list.clear();
        {
            rt::temp!(t, String16);
            self.m_session.release_object_group_string16({
                t.p().construct_from_str(BACKTRACE_OBJECT_GROUP.p().cast());
                t.live()
            });
        }
        self.m().m_instrumentation_finished = true;
        self.m_debugger
            .continue_program(self.m_session.context_group_id(), terminate_on_resume.value_or(Ptr::to(&mut false)));
        DispatchResponse::success(ret);
    }

    pub unsafe fn step_over(
        &self,
        ret: Ptr<DispatchResponse>,
        mut in_skip_list: unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>,
        mut in_enter_ranges: unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>,
    ) {
        let _in_skip_list = rt::guard(in_skip_list.p());
        let _in_enter_ranges = rt::guard(in_enter_ranges.p());
        if !self.is_paused() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_PAUSED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        // Only update the lists once both are valid.
        rt::scoped!(UnorderedMapI32Pair, skip_list = UnorderedMapI32Pair::new());
        rt::scoped!(UnorderedMapI32Pair, enter_ranges = UnorderedMapI32Pair::new());
        if in_skip_list.to_bool() {
            self.process_location_ranges(ret, in_skip_list.deref(), skip_list.p());
            let _res = rt::guard(ret);
            if ret.is_error() {
                core::mem::forget(_res);
                return;
            }
        }
        if in_enter_ranges.to_bool() {
            self.process_location_ranges(ret, in_enter_ranges.deref(), enter_ranges.p());
            let _res = rt::guard(ret);
            if ret.is_error() {
                core::mem::forget(_res);
                return;
            }
        }
        self.m_skip_list.assign_move(skip_list.p());
        self.m_enter_ranges.assign_move(enter_ranges.p());
        {
            rt::temp!(t, String16);
            self.m_session.release_object_group_string16({
                t.p().construct_from_str(BACKTRACE_OBJECT_GROUP.p().cast());
                t.live()
            });
        }
        self.m().m_instrumentation_finished = true;
        self.m_debugger.step_over_statement(self.m_session.context_group_id(), !self.m_enter_ranges.empty());
        DispatchResponse::success(ret);
    }

    pub unsafe fn step_into(
        &self,
        ret: Ptr<DispatchResponse>,
        in_break_on_async_call: optional_2<bool>,
        mut in_skip_list: unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>,
    ) {
        let _in_skip_list = rt::guard(in_skip_list.p());
        if !self.is_paused() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_PAUSED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        if in_skip_list.to_bool() {
            self.process_location_ranges(ret, in_skip_list.deref(), self.m_skip_list.p());
            let _res = rt::guard(ret);
            if ret.is_error() {
                core::mem::forget(_res);
                return;
            }
        } else {
            self.m_skip_list.clear();
        }
        {
            rt::temp!(t, String16);
            self.m_session.release_object_group_string16({
                t.p().construct_from_str(BACKTRACE_OBJECT_GROUP.p().cast());
                t.live()
            });
        }
        self.m().m_instrumentation_finished = true;
        self.m_debugger.step_into_statement(
            self.m_session.context_group_id(),
            in_break_on_async_call.value_or(Ptr::to(&mut false)),
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn step_out(&self, ret: Ptr<DispatchResponse>) {
        if !self.is_paused() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_PAUSED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        self.m_skip_list.clear();
        {
            rt::temp!(t, String16);
            self.m_session.release_object_group_string16({
                t.p().construct_from_str(BACKTRACE_OBJECT_GROUP.p().cast());
                t.live()
            });
        }
        self.m().m_instrumentation_finished = true;
        self.m_debugger.step_out_of_function(self.m_session.context_group_id());
        DispatchResponse::success(ret);
    }

    pub unsafe fn pause_on_async_call(
        &self,
        ret: Ptr<DispatchResponse>,
        mut in_parent_stack_trace_id: unique_ptr<StackTraceId, default_delete<StackTraceId>>,
    ) {
        let _in_parent_stack_trace_id = rt::guard(in_parent_stack_trace_id.p());
        // Deprecated, just return OK.
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_pause_on_exceptions(&self, ret: Ptr<DispatchResponse>, string_pause_state: Ptr<String16>) {
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        let mut pause_state = ExceptionBreakState::NoBreakOnException;
        if {
            rt::object!(t = String16::construct_from_str(c"none".p()));
            (*string_pause_state).eq(t)
        } {
            pause_state = ExceptionBreakState::NoBreakOnException;
        } else if {
            rt::object!(t = String16::construct_from_str(c"all".p()));
            (*string_pause_state).eq(t)
        } {
            pause_state = ExceptionBreakState::BreakOnAnyException;
        } else if {
            rt::object!(t = String16::construct_from_str(c"caught".p()));
            (*string_pause_state).eq(t)
        } {
            pause_state = ExceptionBreakState::BreakOnCaughtException;
        } else if {
            rt::object!(t = String16::construct_from_str(c"uncaught".p()));
            (*string_pause_state).eq(t)
        } {
            pause_state = ExceptionBreakState::BreakOnUncaughtException;
        } else {
            {
                rt::object!(string, t = string_pause_state.utf8());
                rt::object!(string, t_2 = add_str(c"Unknown pause on exceptions mode: ".p(), t));
                DispatchResponse::server_error(ret, t_2);
            }
            return;
        }
        self.set_pause_on_exceptions_impl(pause_state as i32);
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_pause_on_exceptions_impl(&self, pause_state: i32) {
        // TODO(dgozman): this changes the global state and forces all context groups
        // to pause. We should make this flag be per-context-group.
        self.m_debugger.set_pause_on_exceptions_state(ExceptionBreakState::from_raw(pause_state as u32));
        rt::temp!(t, String16);
        self.m_state.set_integer(
            {
                t.p().construct_from_str(PAUSE_ON_EXCEPTIONS_STATE.p().cast());
                t.live()
            },
            pause_state,
        );
    }

    pub unsafe fn evaluate_on_call_frame(
        &self,
        ret: Ptr<DispatchResponse>,
        call_frame_id: Ptr<String16>,
        expression: Ptr<String16>,
        object_group: Ptr<OptionalString16>,
        include_command_line_api: optional_2<bool>,
        silent: optional_2<bool>,
        return_by_value: optional_2<bool>,
        generate_preview: optional_2<bool>,
        throw_on_side_effect: optional_2<bool>,
        timeout: optional_2<f64>,
        scope_number: optional_2<i32>,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
        exception_details: Ptr<unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>>,
    ) {
        if !self.is_paused() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_PAUSED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        rt::object!(scope = CallFrameScope::construct(self.m_session, call_frame_id));
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        if include_command_line_api.value_or(Ptr::to(&mut false)) {
            scope.install_command_line_api();
            if scope.try_catch().has_caught() {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Failed to install command line API".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
        }
        if silent.value_or(Ptr::to(&mut false)) {
            scope.ignore_exceptions_and_mute_console();
        }
        let frame_ordinal = scope.frame_ordinal() as i32;
        rt::scoped!(unique_ptr<StackTraceIterator, default_delete<StackTraceIterator>>, it = StackTraceIterator::create(self.m_isolate, frame_ordinal));
        if it.arrow().cast::<DebugStackTraceIterator>().done() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Could not find call frame with given id".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        if scope_number.has_value() {
            rt::scoped!(unique_ptr<ScopeIterator, default_delete<ScopeIterator>>, scope_iterator = it.arrow().cast::<DebugStackTraceIterator>().get_scope_iterator());
            let mut number = *scope_number.value_mut();
            while !scope_iterator.done() && number > 0 {
                number -= 1;
                scope_iterator.advance();
            }
            if number != 0 || scope_iterator.done() {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Could not find scope with given number".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
        }
        let maybe_result_value: MaybeLocal<Value> = {
            rt::object!(evaluate_scope = EvaluateScope::construct(scope.cast()));
            if timeout.has_value() {
                {
                    rt::object!(DispatchResponse, t = evaluate_scope.set_timeout(*timeout.value_mut() / 1000.0));
                    response.assign_move(t);
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
            }
            it.arrow().cast::<DebugStackTraceIterator>().evaluate(
                to_v8_string(self.m_isolate, expression),
                throw_on_side_effect.value_or(Ptr::to(&mut false)),
                scope_number.value_or(Ptr::to(&mut 0)),
            )
        };
        // Re-initialize after running client's code, as it could have destroyed
        // context or session.
        {
            rt::object!(DispatchResponse, t = scope.initialize());
            response.assign_move(t);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        let mut wrap_options = rt::room!(WrapOptions);
        if generate_preview.value_or(Ptr::to(&mut false)) {
            wrap_options.construct_move(Ptr::to(
                &mut rt::scoped(WrapOptions {
                    mode: WrapMode::Preview,
                    serialization_options: WrapSerializationOptions {
                        max_depth: MAX_INT,
                        additional_parameters: Global::new(),
                    },
                })
                .0,
            ));
        } else {
            wrap_options.construct_move(Ptr::to(
                &mut rt::scoped(WrapOptions {
                    mode: WrapMode::IdOnly,
                    serialization_options: WrapSerializationOptions {
                        max_depth: MAX_INT,
                        additional_parameters: Global::new(),
                    },
                })
                .0,
            ));
        }
        let _wrap_options = rt::guard(wrap_options.p());
        if return_by_value.value_or(Ptr::to(&mut false)) {
            rt::scoped!(
                WrapOptions,
                t = WrapOptions {
                    mode: WrapMode::Json,
                    serialization_options: WrapSerializationOptions {
                        max_depth: MAX_INT,
                        additional_parameters: Global::new()
                    }
                }
            );
            rt::object!(t_2 = WrapOptions::construct_move(t.p()));
            wrap_options.assign_move(t_2);
        }
        rt::temp!(t, String16);
        scope.injected_script().wrap_evaluate_result(
            ret,
            maybe_result_value,
            scope.try_catch(),
            {
                object_group.value_or_i8_array(t.p(), Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]));
                t.live()
            },
            wrap_options.p(),
            throw_on_side_effect.value_or(Ptr::to(&mut false)),
            result,
            exception_details,
        );
    }

    pub unsafe fn set_variable_value(
        &self,
        ret: Ptr<DispatchResponse>,
        mut scope_number: i32,
        variable_name: Ptr<String16>,
        mut new_value_argument: unique_ptr<CallArgument, default_delete<CallArgument>>,
        call_frame_id: Ptr<String16>,
    ) {
        let _new_value_argument = rt::guard(new_value_argument.p());
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        if !self.is_paused() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_PAUSED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        rt::object!(scope = CallFrameScope::construct(self.m_session, call_frame_id));
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        let mut new_value = Local::<Value>::new();
        {
            rt::object!(
                DispatchResponse,
                t = scope.injected_script().resolve_call_argument(new_value_argument.get(), new_value.p())
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        let frame_ordinal = scope.frame_ordinal() as i32;
        rt::scoped!(unique_ptr<StackTraceIterator, default_delete<StackTraceIterator>>, it = StackTraceIterator::create(self.m_isolate, frame_ordinal));
        if it.arrow().cast::<DebugStackTraceIterator>().done() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Could not find call frame with given id".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        rt::scoped!(unique_ptr<ScopeIterator, default_delete<ScopeIterator>>, scope_iterator = it.arrow().cast::<DebugStackTraceIterator>().get_scope_iterator());
        while !scope_iterator.done() && scope_number > 0 {
            scope_number -= 1;
            scope_iterator.advance();
        }
        if scope_number != 0 || scope_iterator.done() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Could not find scope with given number".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        if !scope_iterator.set_variable_value(to_v8_string(self.m_isolate, variable_name), new_value)
            || scope.try_catch().has_caught()
        {
            DispatchResponse::internal_error(ret);
            return;
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_return_value(
        &self,
        ret: Ptr<DispatchResponse>,
        mut protocol_new_value: unique_ptr<CallArgument, default_delete<CallArgument>>,
    ) {
        let _protocol_new_value = rt::guard(protocol_new_value.p());
        if !self.enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        if !self.is_paused() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_PAUSED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(self.m_isolate));
        rt::scoped!(unique_ptr<StackTraceIterator, default_delete<StackTraceIterator>>, iterator = StackTraceIterator::create(self.m_isolate, 0));
        if iterator.arrow().cast::<DebugStackTraceIterator>().done() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Could not find top call frame".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        if iterator.arrow().cast::<DebugStackTraceIterator>().get_return_value().base.is_empty() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Could not update return value at non-return position".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        rt::object!(
            scope = InjectedScriptContextScope::construct(
                self.m_session,
                iterator.arrow().cast::<DebugStackTraceIterator>().get_context_id()
            )
        );
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        let mut new_value = Local::<Value>::new();
        {
            rt::object!(
                DispatchResponse,
                t = scope.injected_script().resolve_call_argument(protocol_new_value.get(), new_value.p())
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        set_return_value(self.m_isolate, new_value);
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_async_call_stack_depth(&self, ret: Ptr<DispatchResponse>, depth: i32) {
        if !self.enabled() && !self.m_session.runtime_agent().enabled() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(DEBUGGER_NOT_ENABLED.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_integer(
                {
                    t.p().construct_from_str(ASYNC_CALL_STACK_DEPTH.p().cast());
                    t.live()
                },
                depth,
            );
        }
        self.m_debugger.set_async_call_stack_depth(self.p(), depth);
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_blackbox_patterns(
        &self,
        ret: Ptr<DispatchResponse>,
        mut patterns: UniquePtrString16Vector,
        skip_anonymous: optional_2<bool>,
    ) {
        let _patterns = rt::guard(patterns.p());
        self.m().m_skip_anonymous_scripts = skip_anonymous.value_or(Ptr::to(&mut false));
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(SKIP_ANONYMOUS_SCRIPTS.p().cast());
                    t.live()
                },
                self.m_skip_anonymous_scripts,
            );
        }
        if patterns.arrow().empty() {
            self.m_blackbox_pattern.assign_ptrrtcvoid(Ptr::null());
            self.reset_blackboxed_state_cache();
            {
                rt::temp!(t, String16);
                self.m_state.remove({
                    t.p().construct_from_str(BLACKBOX_PATTERN.p().cast());
                    t.live()
                });
            }
            DispatchResponse::success(ret);
            return;
        }
        rt::object!(pattern_builder = String16Builder::construct());
        pattern_builder.append_i8(b'(' as i8);
        let mut i: usize = 0;
        while i < patterns.arrow().size().wrapping_sub(1) {
            {
                pattern_builder.append(patterns.deref().index_mut(i));
                rt::object!(t = String16::construct_from_str(c"|".p()));
                pattern_builder.append(t);
            }
            i += 1;
        }
        pattern_builder.append(patterns.arrow().back_mut());
        pattern_builder.append_i8(b')' as i8);
        rt::object!(String16, pattern = pattern_builder.to_string());
        rt::object!(DispatchResponse, response = self.set_blackbox_pattern(pattern));
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        self.reset_blackboxed_state_cache();
        {
            rt::temp!(t, String16);
            self.m_state.set_string(
                {
                    t.p().construct_from_str(BLACKBOX_PATTERN.p().cast());
                    t.live()
                },
                pattern,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_blackbox_execution_contexts(
        &self,
        ret: Ptr<DispatchResponse>,
        mut unique_ids: UniquePtrString16Vector,
    ) {
        let _unique_ids = rt::guard(unique_ids.p());
        self.m_blackboxed_execution_contexts.clear_string16();
        let range = unique_ids.deref();
        for unique_id in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            self.m_blackboxed_execution_contexts.insert_copy_2(unique_id);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_blackbox_pattern(&self, ret: Ptr<DispatchResponse>, pattern: Ptr<String16>) {
        // caseSensitive
        // multiline
        let p = rt::operator_new(size_of::<V8Regex>()).cast::<V8Regex>();
        p.construct(self.m_inspector, pattern, true, false);
        rt::scoped!(unique_ptr<V8Regex, default_delete<V8Regex>>, regex = unique_ptr::<V8Regex, default_delete<V8Regex>>::with_ptr(p));
        if !regex.is_valid() {
            {
                rt::object!(string, t = regex.error_message().utf8());
                rt::object!(string, t_2 = add_str(c"Pattern parser error: ".p(), t));
                DispatchResponse::server_error(ret, t_2);
            }
            return;
        }
        self.m_blackbox_pattern.assign_move::<(), (), ()>(regex.p());
        DispatchResponse::success(ret);
    }

    pub unsafe fn reset_blackboxed_state_cache(&self) {
        let begin = self.m_scripts.begin_mut();
        let end = self.m_scripts.end_mut();
        while !eq(begin, end) {
            let it = begin.deref();
            it.second.reset_blackboxed_state_cache();
            begin.inc();
        }
    }

    pub unsafe fn set_blackboxed_ranges(
        &self,
        ret: Ptr<DispatchResponse>,
        script_id: Ptr<String16>,
        mut in_positions: unique_ptr<VectorScriptPosition, default_delete<VectorScriptPosition>>,
    ) {
        let _in_positions = rt::guard(in_positions.p());
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !self.get_script_by_id(script_id, no_gc).is_null() {
                script.assign(*self.m_scripts.at_mut(script_id));
            }
        }
        if !script.to_bool() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"No script with passed id.".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        if in_positions.empty() {
            self.m_blackboxed_positions.erase_value_3(script_id);
            script.reset_blackboxed_state_cache();
            DispatchResponse::success(ret);
            return;
        }
        rt::scoped!(VectorI32PairI32, positions = VectorI32PairI32::new());
        positions.reserve(in_positions.size());
        let range = in_positions.deref();
        for position in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            is_valid_position(ret, position.get());
            let _res = rt::guard(ret);
            if ret.is_error() {
                core::mem::forget(_res);
                return;
            }
            positions.push_back_move(make_pair::<i32, i32, _, _, i32, i32>(
                position.get_line_number(),
                position.get_column_number(),
            ));
        }
        rt::object!(DispatchResponse, res = is_valid_range_of_positions(positions.p()));
        if res.is_error() {
            *ret.m() = DispatchResponse::new_move(res);
            return;
        }
        self.m_blackboxed_positions.index_copy(script_id).assign_value_pair(positions.p());
        script.reset_blackboxed_state_cache();
        DispatchResponse::success(ret);
    }

    pub unsafe fn current_call_frames(
        &self,
        ret: Ptr<DispatchResponse>,
        result: Ptr<unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>>,
    ) {
        if !self.is_paused() {
            result.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>>(
                    VectorCallFrame::new(),
                ))
                .0,
            ));
            DispatchResponse::success(ret);
            return;
        }
        let _handles = rt::scoped(HandleScope::new(self.m_isolate));
        result.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>>(
                VectorCallFrame::new(),
            ))
            .0,
        ));
        rt::scoped!(unique_ptr<StackTraceIterator, default_delete<StackTraceIterator>>, iterator = StackTraceIterator::create(self.m_isolate, 0));
        let mut frame_ordinal: i32 = 0;
        while !iterator.arrow().cast::<DebugStackTraceIterator>().done() {
            {
                let context_id = iterator.arrow().cast::<DebugStackTraceIterator>().get_context_id();
                rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
                rt::scoped!(shared_ptr<InspectedContext>, inspected_context = <shared_ptr<InspectedContext>>::new());
                if context_id != 0 {
                    rt::object!(
                        DispatchResponse,
                        t = self.m_session.find_injected_script(context_id, injected_script.p(), inspected_context.p())
                    );
                }
                rt::object!(
                    String16,
                    call_frame_id =
                        RemoteCallFrameId::serialize(self.m_session.isolate_id(), context_id, frame_ordinal)
                );
                let loc = iterator.arrow().cast::<DebugStackTraceIterator>().get_source_location();
                rt::scoped!(unique_ptr<VectorScope, default_delete<VectorScope>>, scopes = unique_ptr::<VectorScope, default_delete<VectorScope>>::new());
                rt::scoped!(unique_ptr<ScopeIterator, default_delete<ScopeIterator>>, scope_iterator = iterator.arrow().cast::<DebugStackTraceIterator>().get_scope_iterator());
                build_scopes(ret, self.m_isolate, scope_iterator.get(), injected_script.get(), scopes.p());
                let _res = rt::guard(ret);
                if !ret.is_success() {
                    core::mem::forget(_res);
                    return;
                }
                rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, protocol_receiver = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
                if injected_script.to_bool() {
                    let mut receiver = Local::<Value>::new();
                    if iterator.arrow().cast::<DebugStackTraceIterator>().get_receiver().to_local(receiver.p()) {
                        {
                            rt::temp!(t, String16);
                            rt::temp!(t_3, WrapOptions);
                            rt::temp!(t_4, WrapOptions);
                            rt::object!(
                                DispatchResponse,
                                t_2 = injected_script.wrap_object(
                                    receiver,
                                    {
                                        t.p().construct_from_str(BACKTRACE_OBJECT_GROUP.p().cast());
                                        t.live()
                                    },
                                    {
                                        *t_3.p().m() = WrapOptions {
                                            mode: WrapMode::IdOnly,
                                            serialization_options: WrapSerializationOptions {
                                                max_depth: MAX_INT,
                                                additional_parameters: Global::new(),
                                            },
                                        };
                                        t_4.p().construct_move(t_3.live());
                                        t_4.live()
                                    },
                                    protocol_receiver.p()
                                )
                            );
                            ret.assign_move(t_2);
                        }
                        if !ret.is_success() {
                            core::mem::forget(_res);
                            return;
                        }
                    }
                }
                if !protocol_receiver.to_bool() {
                    rt::scoped!(RemoteObjectBuilder<0>, t = RemoteObject::create());
                    rt::temp!(t_2, String16);
                    rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, t_3 = t.set_type({
                        t_2.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_UNDEFINED.p());
                        t_2.live()
                    }).build());
                    protocol_receiver.assign_move::<(), (), ()>(t_3.p());
                }
                let script = iterator.arrow().cast::<DebugStackTraceIterator>().get_script();
                rt::dcheck!(!script.base.base.is_empty());
                rt::scoped!(unique_ptr<Location, default_delete<Location>>, location = {
                    rt::scoped!(LocationBuilder<0>, t = Location::create());
                    rt::temp!(t_2, String16);
                    t.set_script_id({
                        String16::from_integer(t_2.p(), script.id());
                        t_2.live()
                    }).set_line_number(loc.get_line_number()).set_column_number(loc.get_column_number()).build()
                });
                rt::scoped!(unique_ptr<CallFrame, default_delete<CallFrame>>, frame = {
                    rt::scoped!(CallFrameBuilder<0>, t = CallFrame::create());
                    rt::temp!(t_2, String16);
                    rt::temp!(t_3, String16);
                    t.set_call_frame_id(call_frame_id).set_function_name({
                        to_protocol_string(t_2.p(), self.m_isolate, iterator.arrow().cast::<DebugStackTraceIterator>().get_function_debug_name());
                        t_2.live()
                    }).set_location(unique_ptr::new_move(location.p())).set_url({
                        *t_3.p().m() = String16::new();
                        t_3.live()
                    }).set_scope_chain(unique_ptr::new_move(scopes.p())).set_this(unique_ptr::new_move(protocol_receiver.p())).set_can_be_restarted(iterator.arrow().cast::<DebugStackTraceIterator>().can_be_restarted()).build()
                });
                let func_loc = iterator.arrow().cast::<DebugStackTraceIterator>().get_function_location();
                if !func_loc.is_empty() {
                    rt::temp!(t, LocationBuilder<0>);
                    rt::temp!(t_2, String16);
                    frame.set_function_location(
                        ({
                            *t.p().m() = Location::create();
                            t.live()
                        })
                        .set_script_id({
                            String16::from_integer(t_2.p(), script.id());
                            t_2.live()
                        })
                        .set_line_number(func_loc.get_line_number())
                        .set_column_number(func_loc.get_column_number())
                        .build(),
                    );
                }
                let return_value = iterator.arrow().cast::<DebugStackTraceIterator>().get_return_value();
                if !return_value.base.is_empty() && injected_script.to_bool() {
                    rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, value = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
                    {
                        rt::temp!(t, String16);
                        rt::temp!(t_2, WrapOptions);
                        rt::temp!(t_3, WrapOptions);
                        rt::object!(
                            DispatchResponse,
                            t_4 = injected_script.wrap_object(
                                return_value,
                                {
                                    t.p().construct_from_str(BACKTRACE_OBJECT_GROUP.p().cast());
                                    t.live()
                                },
                                {
                                    *t_2.p().m() = WrapOptions {
                                        mode: WrapMode::IdOnly,
                                        serialization_options: WrapSerializationOptions {
                                            max_depth: MAX_INT,
                                            additional_parameters: Global::new(),
                                        },
                                    };
                                    t_3.p().construct_move(t_2.live());
                                    t_3.live()
                                },
                                value.p()
                            )
                        );
                        ret.assign_move(t_4);
                    }
                    if !ret.is_success() {
                        core::mem::forget(_res);
                        return;
                    }
                    frame.set_return_value(unique_ptr::new_move(value.p()));
                }
                result.emplace_back_with_arg::<unique_ptr<CallFrame, default_delete<CallFrame>>, _>(frame.p());
            }
            iterator.arrow().cast::<DebugStackTraceIterator>().advance();
            frame_ordinal = frame_ordinal.wrapping_add(1);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn current_async_stack_trace(&self) -> unique_ptr<StackTrace, default_delete<StackTrace>> {
        rt::scoped!(shared_ptr<AsyncStackTrace>, async_parent = self.m_debugger.current_async_parent());
        if !async_parent.to_bool() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        async_parent
            .build_inspector_object(self.m_debugger, self.m_debugger.max_async_call_chain_depth().wrapping_sub(1))
    }

    pub unsafe fn current_external_stack_trace(&self) -> unique_ptr<StackTraceId, default_delete<StackTraceId>> {
        let external_parent = self.m_debugger.current_external_parent();
        if external_parent.is_invalid() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let t = rt::room!(V8DebuggerId);
        rt::scoped!(StackTraceIdBuilder<0>, t_3 = StackTraceId::create());
        rt::temp!(t_4, String16);
        rt::temp!(t_2, String16);
        t_3.set_id({
            stack_trace_id_to_string(t_4.p(), external_parent.id);
            t_4.live()
        })
        .set_debugger_id({
            t.construct(external_parent.debugger_id);
            t.to_string(t_2.p());
            t_2.live()
        })
        .build()
    }

    pub unsafe fn is_paused(&self) -> bool {
        self.m_debugger.is_paused_in_context_group(self.m_session.context_group_id())
    }
}

pub unsafe fn get_script_language(ret: Ptr<String16>, script: Ptr<V8DebuggerScript>) {
    match script.get_language() {
        V8DebuggerScriptLanguage::WebAssembly => {
            ret.construct_from_str(WEB_ASSEMBLY.p().cast());
        }
        V8DebuggerScriptLanguage::JavaScript => {
            ret.construct_from_str(JAVA_SCRIPT.p().cast());
        }
    }
}

pub unsafe fn get_debug_symbol_type_name(type_: DebugSymbolsType) -> Ptr<i8> {
    match type_ {
        DebugSymbolsType::SourceMap => *SOURCE_MAP.p(),
        DebugSymbolsType::EmbeddedDWARF => *EMBEDDED_DWARF.p(),
        DebugSymbolsType::ExternalDWARF => *EXTERNAL_DWARF.p(),
    }
}

pub unsafe fn get_debug_symbols(
    script: Ptr<V8DebuggerScript>,
    debug_symbols: Ptr<unique_ptr<VectorDebugSymbols, default_delete<VectorDebugSymbols>>>,
) {
    rt::object!(vector<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>>, v8_script_debug_symbols = script.get_debug_symbols());
    debug_symbols.assign_move::<(), (), ()>(Ptr::to(
        &mut rt::scoped(make_unique::<_, unique_ptr<VectorDebugSymbols, default_delete<VectorDebugSymbols>>>(
            VectorDebugSymbols::new(),
        ))
        .0,
    ));
    let mut i: usize = 0;
    while i < v8_script_debug_symbols.size() {
        {
            let symbol = v8_script_debug_symbols.index_mut(i);
            rt::scoped!(unique_ptr<DebugSymbols, default_delete<DebugSymbols>>, protocol_debug_symbol = {
                rt::scoped!(DebugSymbolsBuilder<0>, t = DebugSymbols::create());
                rt::temp!(t_2, String16);
                t.set_type({
                    t_2.p().construct_from_str(get_debug_symbol_type_name(symbol.type_));
                    t_2.live()
                }).build()
            });
            if symbol.external_url.size() > 0 {
                rt::temp!(t, String16);
                protocol_debug_symbol.set_external_url({
                    t.p().construct_str(symbol.external_url.data(), symbol.external_url.size());
                    t.live()
                });
            }
            debug_symbols.emplace_back_with_arg::<unique_ptr<DebugSymbols, default_delete<DebugSymbols>>, _>(
                protocol_debug_symbol.p(),
            );
        }
        i += 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredMakeWeakScope {
    pub script: Ptr<V8DebuggerScript>,
}

impl DeferredMakeWeakScope {
    #[inline]
    pub unsafe fn new(script: Ptr<V8DebuggerScript>) -> Self { Self { script } }

    #[inline]
    pub unsafe fn destroy(&self) { self.script.make_weak(); }
}

impl rt::Destroy for DeferredMakeWeakScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeferredMakeWeakScope) { DeferredMakeWeakScope::destroy(&*this) }
}

impl V8DebuggerAgentImpl {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn did_parse_source(&self, mut script: unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>) {
        let _script = rt::guard(script.p());
        let _handles = rt::scoped(HandleScope::new(self.m_isolate));
        if script.had_compile_error() {
            rt::object!(String16, script_source = script.source(0, (2147483647u32 * 2 + 1) as usize));
            {
                rt::temp!(t, String16);
                script.set_source_url({
                    find_source_url(t.p(), script_source, false);
                    t.live()
                });
            }
            {
                rt::temp!(t, String16);
                script.set_source_mapping_url({
                    find_source_map_url(t.p(), script_source, false);
                    t.live()
                });
            }
            rt::temp!(t, String16);
            script.set_build_id({
                find_debug_id(t.p(), script_source, false);
                t.live()
            });
        }
        let context_id = script.execution_context_id();
        let context_group_id = self.m_inspector.context_group_id_i32(context_id);
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected = self.m_inspector.get_context_with_context_id(context_group_id, context_id)
        );
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, execution_context_aux_data = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new());
        if inspected.to_bool() {
            // Script reused between different groups/sessions can have a stale
            // execution context id.
            rt::object!(String16, mut aux = inspected.aux_data());
            rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
            convert_json_to_cbor_u16(span::with_first(aux.characters16(), aux.length()), cbor.p());
            execution_context_aux_data.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(DictionaryValue::cast_unique_ptr(Protocol::Value::parse_binary(
                    cbor.data_mut(),
                    cbor.size(),
                )))
                .0,
            ));
        }
        let mut has_source_url_comment = script.has_source_url_comment();
        let mut is_module = script.is_module();
        rt::scoped!(String16, script_id = String16::new_copy(script.script_id()));
        rt::scoped!(String16, script_url = String16::new_copy(script.source_url()));
        rt::scoped!(String16, embedder_name = String16::new_copy(script.embedder_name()));
        rt::object!(String16, script_language = get_script_language(script.deref()));
        let mut code_offset = optional_2::<i32>::new();
        rt::scoped!(unique_ptr<VectorDebugSymbols, default_delete<VectorDebugSymbols>>, debug_symbols = unique_ptr::<VectorDebugSymbols, default_delete<VectorDebugSymbols>>::new());
        if matches!(script.get_language(), V8DebuggerScriptLanguage::WebAssembly) {
            code_offset = optional_2::from_value(script.code_offset());
            get_debug_symbols(script.deref(), debug_symbols.p());
        }
        let script_2 = script.p();
        self.m_scripts.index_copy(script_id.p()).assign_unique_ptr::<default_delete<V8DebuggerScript>, _>(script_2);
        let script_iterator = self.m_scripts.find_mut(script_id.p());
        // DCHECK(scriptIterator != m_scripts.end());
        let script_ref = script_iterator.second.get();
        // Release the strong reference once we exit 'didParseSource', to get notified
        // when debugger is the only one that holds the script. Has to be done after
        // script was added to m_scripts.
        let _weak_scope = rt::scoped(DeferredMakeWeakScope::new(script_ref));
        // V8 could create functions for parsed scripts before reporting and asks
        // inspector about blackboxed state, we should reset state each time when we
        // make any change that change isFunctionBlackboxed output - adding parsed
        // script is changing.
        script_ref.reset_blackboxed_state_cache();
        rt::scoped!(
            OptionalString16,
            source_map_url_param = OptionalString16::from_value_2(script_ref.source_mapping_url())
        );
        let has_source_url_param: Ptr<bool> =
            if has_source_url_comment { has_source_url_comment.p() } else { Ptr::null() };
        let is_module_param: Ptr<bool> = if is_module { is_module.p() } else { Ptr::null() };
        rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, stack = V8StackTraceImpl::capture(self.m_inspector.debugger(), 1));
        rt::scoped!(unique_ptr<StackTrace, default_delete<StackTrace>>, stack_trace = if stack.to_bool() && !stack.is_empty() { stack.build_inspector_object_impl_with_max_async_depth(self.m_debugger, 0) } else { unique_ptr::<StackTrace, default_delete<StackTrace>>::from_ptrrtcvoid(Ptr::null()) });
        if script_ref.had_compile_error() {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, OptionalString16);
                rt::temp!(t_3, OptionalString16);
                rt::temp!(t_4, OptionalString16);
                self.m_frontend.script_failed_to_parse(
                    script_id.p(),
                    script_url.p(),
                    script_ref.start_line(),
                    script_ref.start_column(),
                    script_ref.end_line(),
                    script_ref.end_column(),
                    context_id,
                    script_ref.hash(),
                    {
                        script_ref.build_id(t.p());
                        t.live()
                    },
                    unique_ptr::new_move(execution_context_aux_data.p()),
                    {
                        t_2.p().construct_move(source_map_url_param.p());
                        t_2.live()
                    },
                    optional_2::<bool>::from_value_bool_ptr(has_source_url_param),
                    optional_2::<bool>::from_value_bool_ptr(is_module_param),
                    optional_2::from_value(script_ref.length()),
                    unique_ptr::new_move(stack_trace.p()),
                    code_offset,
                    {
                        *t_3.p().m() = OptionalString16::from_value_string16(script_language);
                        t_3.live()
                    },
                    {
                        *t_4.p().m() = OptionalString16::from_value_2(embedder_name.p());
                        t_4.live()
                    },
                );
            }
            return;
        }
        let breakpoint_hints: Ptr<DictionaryValue> = {
            rt::temp!(t, String16);
            self.m_state.get_object({
                t.p().construct_from_str(BREAKPOINT_HINTS.p().cast());
                t.live()
            })
        };
        rt::object!(resolved_breakpoints = MapLocation::construct());
        let begin = self.m_url_breakpoints.begin_mut();
        let end = self.m_url_breakpoints.end_mut();
        while ne(begin, end) {
            'next: {
                let pair = begin.deref();
                let breakpoint_id = pair.first.p();
                let info = pair.second.p();
                rt::scoped!(Matcher, matcher = Matcher::new(self.m_inspector, info.breakpoint_type, info.selector.p()));
                if !matcher.matches(script_ref) {
                    break 'next;
                }
                rt::dcheck!(self.enabled());
                let mut line_number = info.line_number;
                let mut column_number = info.column_number.value_or(Ptr::to(&mut 0));
                let hint: Ptr<DictionaryValue> =
                    if !breakpoint_hints.is_null() { breakpoint_hints.get_object(breakpoint_id) } else { Ptr::null() };
                if !hint.is_null() {
                    adjust_breakpoint_location(script_ref, hint, line_number.p(), column_number.p());
                }
                rt::scoped!(unique_ptr<Location, default_delete<Location>>, location = self.set_breakpoint_impl_string16(breakpoint_id, script_id.p(), info.condition.p(), line_number, column_number));
                if location.to_bool() {
                    resolved_breakpoints.emplace::<Ptr<String16>, unique_ptr<Location, default_delete<Location>>, _, __tree_node<ValueTypeLocation, PairString16ConstLocation>, allocator<__tree_node<ValueTypeLocation, PairString16ConstLocation>>>(breakpoint_id, location.p());
                }
            }
            begin.inc();
        }
        rt::scoped!(unique_ptr<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>>, resolved_breakpoint_objects = if !resolved_breakpoints.empty() { make_unique::<_, unique_ptr<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>>>(VectorResolvedBreakpoint::new()) } else { unique_ptr::<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>>::from_ptrrtcvoid(Ptr::null()) });
        let begin_2 = resolved_breakpoints.begin_mut();
        let end_2 = resolved_breakpoints.end_mut();
        while ne(begin_2, end_2) {
            let pair = begin_2.deref();
            resolved_breakpoint_objects.emplace_back_with_arg::<unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>, Ptr<unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>>>(Ptr::to(&mut rt::scoped(Ptr::to(&mut rt::scoped(ResolvedBreakpoint::create()).0).set_breakpoint_id(pair.first.p()).set_location(ProtocolObject::<Location>::clone(&pair.second)).build()).0));
            begin_2.inc();
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, OptionalString16);
            rt::temp!(t_3, OptionalString16);
            rt::temp!(t_4, OptionalString16);
            self.m_frontend.script_parsed(
                script_id.p(),
                script_url.p(),
                script_ref.start_line(),
                script_ref.start_column(),
                script_ref.end_line(),
                script_ref.end_column(),
                context_id,
                script_ref.hash(),
                {
                    script_ref.build_id(t.p());
                    t.live()
                },
                unique_ptr::new_move(execution_context_aux_data.p()),
                optional_2::from_value(/* isLiveEdit */ false),
                {
                    t_2.p().construct_move(source_map_url_param.p());
                    t_2.live()
                },
                optional_2::<bool>::from_value_bool_ptr(has_source_url_param),
                optional_2::<bool>::from_value_bool_ptr(is_module_param),
                optional_2::from_value(script_ref.length()),
                unique_ptr::new_move(stack_trace.p()),
                code_offset,
                {
                    *t_3.p().m() = OptionalString16::from_value_string16(script_language);
                    t_3.live()
                },
                unique_ptr::new_move(debug_symbols.p()),
                {
                    *t_4.p().m() = OptionalString16::from_value_2(embedder_name.p());
                    t_4.live()
                },
                unique_ptr::new_move(resolved_breakpoint_objects.p()),
            );
        }
        let begin_3 = resolved_breakpoints.begin_mut();
        let end_3 = resolved_breakpoints.end_mut();
        while ne(begin_3, end_3) {
            let pair = begin_3.deref();
            self.m_frontend.breakpoint_resolved(pair.first.p(), unique_ptr::new_move(pair.second.p()));
            begin_3.inc();
        }
        self.set_script_instrumentation_breakpoint_if_needed(script_ref);
    }

    pub unsafe fn set_script_instrumentation_breakpoint_if_needed(&self, script_ref: Ptr<V8DebuggerScript>) {
        let breakpoints: Ptr<DictionaryValue> = {
            rt::temp!(t, String16);
            self.m_state.get_object({
                t.p().construct_from_str(INSTRUMENTATION_BREAKPOINTS.p().cast());
                t.live()
            })
        };
        if breakpoints.is_null() {
            return;
        }
        let is_blackboxed: bool = {
            rt::local!(t, interface_types::Location);
            rt::local!(t_2, interface_types::Location);
            self.is_function_blackboxed(
                script_ref.script_id(),
                {
                    t.construct_with_line_number(0, 0);
                    t
                },
                {
                    t_2.construct_with_line_number(script_ref.end_line(), script_ref.end_column());
                    t_2
                },
            )
        };
        if is_blackboxed {
            return;
        }
        rt::scoped!(String16, source_map_url = String16::new_copy(script_ref.source_mapping_url()));
        rt::local!(breakpoint_id, String16);
        {
            rt::object!(t = String16::construct_from_str(*BEFORE_SCRIPT_EXECUTION.p()));
            generate_instrumentation_breakpoint_id(breakpoint_id, t);
        }
        let _breakpoint_id = rt::guard(breakpoint_id);
        if breakpoints.get(breakpoint_id).is_null() {
            if source_map_url.is_empty() {
                return;
            }
            {
                rt::object!(t = String16::construct_from_str(*BEFORE_SCRIPT_WITH_SOURCE_MAP_EXECUTION.p()));
                rt::object!(String16, t_2 = generate_instrumentation_breakpoint_id(t));
                breakpoint_id.assign_move(t_2);
            }
            if breakpoints.get(breakpoint_id).is_null() {
                return;
            }
        }
        let mut debugger_breakpoint_id: i32 = 0;
        if !script_ref.set_instrumentation_breakpoint(debugger_breakpoint_id.p()) {
            return;
        }
        self.m_debugger_breakpoint_id_to_breakpoint_id.index_copy(debugger_breakpoint_id.p()).assign(breakpoint_id);
        self.m_breakpoint_id_to_debugger_breakpoint_ids
            .index_copy(breakpoint_id)
            .push_back_copy(debugger_breakpoint_id);
    }

    /// Interface for V8InspectorImpl
    pub unsafe fn did_pause_on_instrumentation(&self, instrumentation_id: i32) {
        rt::object!(break_reason = String16::construct_from_str(*OTHER.p()));
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, break_aux_data = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new());
        rt::scoped!(unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>, protocol_call_frames = unique_ptr::<VectorCallFrame, default_delete<VectorCallFrame>>::new());
        rt::object!(DispatchResponse, response = self.current_call_frames(protocol_call_frames.p()));
        if !response.is_success() {
            protocol_call_frames.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>>(
                    VectorCallFrame::new(),
                ))
                .0,
            ));
        }
        if !eq(
            self.m_debugger_breakpoint_id_to_breakpoint_id.find_mut_3(instrumentation_id.p()),
            self.m_debugger_breakpoint_id_to_breakpoint_id.end_mut(),
        ) {
            // DCHECK_GT(protocolCallFrames->size(), 0);
            if !protocol_call_frames.empty() {
                self.m().m_instrumentation_finished = false;
                {
                    rt::object!(t = String16::construct_from_str(*INSTRUMENTATION.p()));
                    break_reason.assign_move(t);
                }
                rt::object!(String16, mut script_id = protocol_call_frames.at_mut(0).get_location().get_script_id());
                // DCHECK_NE(m_scripts.find(scriptId), m_scripts.end());
                let script = self.m_scripts.index_copy(script_id.p());
                break_aux_data.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(DictionaryValue::create()).0));
                {
                    rt::temp!(t, String16);
                    break_aux_data.set_string(
                        {
                            t.p().construct_from_str(c"scriptId".p());
                            t.live()
                        },
                        script.script_id(),
                    );
                }
                {
                    rt::temp!(t, String16);
                    break_aux_data.set_string(
                        {
                            t.p().construct_from_str(c"url".p());
                            t.live()
                        },
                        script.source_url(),
                    );
                }
                if !script.source_mapping_url().is_empty() {
                    rt::temp!(t, String16);
                    break_aux_data.set_string(
                        {
                            t.p().construct_from_str(c"sourceMapURL".p());
                            t.live()
                        },
                        script.source_mapping_url(),
                    );
                }
            }
        }
        self.m_frontend.paused(
            unique_ptr::new_move(protocol_call_frames.p()),
            break_reason,
            unique_ptr::new_move(break_aux_data.p()),
            make_unique(vector::<String16, allocator<String16>>::new()),
            self.current_async_stack_trace(),
            self.current_external_stack_trace(),
            unique_ptr::new(),
        );
    }

    pub unsafe fn did_pause(
        &self,
        context_id: i32,
        exception: Local<Value>,
        hit_breakpoints: Ptr<vector<i32, allocator<i32>>>,
        exception_type: ExceptionType,
        is_uncaught: bool,
        break_reasons: BreakReasons,
    ) {
        let _handles = rt::scoped(HandleScope::new(self.m_isolate));
        // The step that owned the skip list and enter ranges is over. Every new step
        // command supplies its own.
        self.m_skip_list.clear();
        self.m_enter_ranges.clear();
        rt::scoped!(vector<PairString16, allocator<PairString16>>, hit_reasons = vector::<PairString16, allocator<PairString16>>::new());
        if break_reasons.contains(BreakReason::OOM) {
            let mut t: Ptr<rt::c_void> = Ptr::null();
            let mut t_2 = rt::room!(pair<Ptr<i8>, Ptr<rt::c_void>>);
            rt::object!(
                t_3 = PairString16::construct_from_pair({
                    t_2 = make_pair::<Ptr<Ptr<i8>>, Ptr<rt::c_void>, _, _, Ptr<i8>, Ptr<rt::c_void>>(*OOM.p(), t.p());
                    t_2.p()
                })
            );
            hit_reasons.push_back_move_2(t_3);
        } else if break_reasons.contains(BreakReason::Assert) {
            let mut t: Ptr<rt::c_void> = Ptr::null();
            let mut t_2 = rt::room!(pair<Ptr<i8>, Ptr<rt::c_void>>);
            rt::object!(
                t_3 = PairString16::construct_from_pair({
                    t_2 =
                        make_pair::<Ptr<Ptr<i8>>, Ptr<rt::c_void>, _, _, Ptr<i8>, Ptr<rt::c_void>>(*ASSERT.p(), t.p());
                    t_2.p()
                })
            );
            hit_reasons.push_back_move_2(t_3);
        } else if break_reasons.contains(BreakReason::Exception) {
            rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
            rt::scoped!(shared_ptr<InspectedContext>, inspected_context = <shared_ptr<InspectedContext>>::new());
            {
                rt::object!(
                    DispatchResponse,
                    t = self.m_session.find_injected_script(context_id, injected_script.p(), inspected_context.p())
                );
            }
            if injected_script.to_bool() {
                rt::object!(
                    break_reason =
                        String16::construct_from_str(if matches!(exception_type, ExceptionType::PromiseRejection) {
                            *PROMISE_REJECTION.p()
                        } else {
                            *EXCEPTION.p()
                        })
                );
                rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, obj = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, WrapOptions);
                    rt::temp!(t_3, WrapOptions);
                    rt::object!(
                        DispatchResponse,
                        t_4 = injected_script.wrap_object(
                            exception,
                            {
                                t.p().construct_from_str(BACKTRACE_OBJECT_GROUP.p().cast());
                                t.live()
                            },
                            {
                                *t_2.p().m() = WrapOptions {
                                    mode: WrapMode::IdOnly,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::new(),
                                    },
                                };
                                t_3.p().construct_move(t_2.live());
                                t_3.live()
                            },
                            obj.p()
                        )
                    );
                }
                rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, break_aux_data = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new());
                if obj.to_bool() {
                    rt::scoped!(vector<u8, allocator<u8>>, serialized = vector::<u8, allocator<u8>>::new());
                    obj.append_serialized(serialized.p());
                    break_aux_data.assign_move::<(), (), ()>(Ptr::to(
                        &mut rt::scoped(DictionaryValue::cast_unique_ptr(Protocol::Value::parse_binary(
                            serialized.data_mut(),
                            serialized.size(),
                        )))
                        .0,
                    ));
                    rt::temp!(t, String16);
                    break_aux_data.set_boolean(
                        {
                            t.p().construct_from_str(c"uncaught".p());
                            t.live()
                        },
                        is_uncaught,
                    );
                }
                rt::object!(
                    PairString16,
                    t = make_pair_2::<
                        Ptr<String16>,
                        unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
                        String16,
                        unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
                        Ptr<String16>,
                    >(break_reason, break_aux_data.p())
                );
                hit_reasons.push_back_move_2(t);
            }
        }
        if break_reasons.contains(BreakReason::Step) || break_reasons.contains(BreakReason::AsyncStep) {
            let mut t: Ptr<rt::c_void> = Ptr::null();
            let mut t_2 = rt::room!(pair<Ptr<i8>, Ptr<rt::c_void>>);
            rt::object!(
                t_3 = PairString16::construct_from_pair({
                    t_2 = make_pair::<Ptr<Ptr<i8>>, Ptr<rt::c_void>, _, _, Ptr<i8>, Ptr<rt::c_void>>(*STEP.p(), t.p());
                    t_2.p()
                })
            );
            hit_reasons.push_back_move_2(t_3);
        }
        rt::scoped!(
            UniquePtrString16Vector,
            hit_breakpoint_ids =
                make_unique::<_, UniquePtrString16Vector>(vector::<String16, allocator<String16>>::new())
        );
        let mut hit_regular_breakpoint = false;
        for id in rt::each(hit_breakpoints.begin().__i, hit_breakpoints.end().__i) {
            let breakpoint_iterator = self.m_debugger_breakpoint_id_to_breakpoint_id.find_mut_3(id);
            if eq(breakpoint_iterator, self.m_debugger_breakpoint_id_to_breakpoint_id.end_mut()) {
                continue;
            }
            let breakpoint_id = breakpoint_iterator.second.p();
            hit_breakpoint_ids.arrow().emplace_back_with_arg_2::<Ptr<String16>, String16>(breakpoint_id);
            let mut type_: BreakpointType = 0;
            let url_breakpoint = self.m_url_breakpoints.find_mut(breakpoint_id);
            if ne(url_breakpoint, self.m_url_breakpoints.end_mut()) {
                type_ = url_breakpoint.arrow().second.breakpoint_type;
            } else {
                parse_breakpoint_id(breakpoint_id, type_.p(), Ptr::null(), Ptr::null(), Ptr::null());
            }
            if type_ == breakpoint_type::DEBUG_COMMAND {
                let mut t: Ptr<rt::c_void> = Ptr::null();
                let mut t_2 = rt::room!(pair<Ptr<i8>, Ptr<rt::c_void>>);
                rt::object!(
                    t_3 = PairString16::construct_from_pair({
                        t_2 = make_pair::<Ptr<Ptr<i8>>, Ptr<rt::c_void>, _, _, Ptr<i8>, Ptr<rt::c_void>>(
                            *DEBUG_COMMAND.p(),
                            t.p(),
                        );
                        t_2.p()
                    })
                );
                hit_reasons.push_back_move_2(t_3);
            } else {
                hit_regular_breakpoint = true;
            }
        }
        let mut i: usize = 0;
        while i < self.m_break_reason.size() {
            hit_reasons.push_back_move_2(self.m_break_reason.index_mut(i));
            i += 1;
        }
        self.clear_break_details();
        // Make sure that we only include (other: nullptr) once.
        rt::object!(
            other_hit_reason = PairString16::construct_from_pair(Ptr::to(&mut make_pair::<
                Ptr<Ptr<i8>>,
                Ptr<rt::c_void>,
                _,
                Ptr<Ptr<rt::c_void>>,
                Ptr<i8>,
                Ptr<rt::c_void>,
            >(
                *OTHER.p(), Ptr::to(&mut Ptr::null())
            )))
        );
        let other_break_reasons = hit_regular_breakpoint || hit_break_reason_encoded_as_other(break_reasons);
        if other_break_reasons
            && eq_wrap_iter(
                find_ptr_wrap_iter(hit_reasons.begin_mut(), hit_reasons.end_mut(), other_hit_reason),
                hit_reasons.end_mut(),
            )
        {
            let mut t: Ptr<rt::c_void> = Ptr::null();
            let mut t_2 = rt::room!(pair<Ptr<i8>, Ptr<rt::c_void>>);
            rt::object!(
                t_3 = PairString16::construct_from_pair({
                    t_2 = make_pair::<Ptr<Ptr<i8>>, Ptr<rt::c_void>, _, _, Ptr<i8>, Ptr<rt::c_void>>(*OTHER.p(), t.p());
                    t_2.p()
                })
            );
            hit_reasons.push_back_move_2(t_3);
        }
        // We should always know why we pause: either the pause relates to this agent
        // (`hitReason` is non empty), or it relates to another agent (hit a
        // breakpoint there, or a triggered pause was scheduled by other agent).
        // DCHECK(hitReasons.size() > 0 || !hitBreakpoints.empty() ||
        //     breakReasons.contains(v8::debug::BreakReason::Agent));
        rt::object!(break_reason = String16::construct_from_str(*OTHER.p()));
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, break_aux_data = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new());
        if hit_reasons.size() == 1 {
            break_reason.assign(hit_reasons.index_mut(0).first.p());
            break_aux_data.assign_move::<(), (), ()>(hit_reasons.index_mut(0).second.p());
        } else if hit_reasons.size() > 1 {
            {
                rt::object!(t = String16::construct_from_str(*AMBIGUOUS.p()));
                break_reason.assign_move(t);
            }
            rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, reasons = ListValue::create());
            let mut i: usize = 0;
            while i < hit_reasons.size() {
                {
                    rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, reason = DictionaryValue::create());
                    {
                        rt::temp!(t, String16);
                        reason.set_string(
                            {
                                t.p().construct_from_str(c"reason".p());
                                t.live()
                            },
                            hit_reasons.index_mut(i).first.p(),
                        );
                    }
                    if hit_reasons.index_mut(i).second.to_bool() {
                        rt::temp!(t, String16);
                        reason.set_object(
                            {
                                t.p().construct_from_str(c"auxData".p());
                                t.live()
                            },
                            unique_ptr::new_move(hit_reasons.index_mut(i).second.p()),
                        );
                    }
                    reasons.push_value(
                        unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::from_unique_ptr(reason.p()),
                    );
                }
                i += 1;
            }
            break_aux_data.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(DictionaryValue::create()).0));
            rt::temp!(t, String16);
            break_aux_data.set_array(
                {
                    t.p().construct_from_str(c"reasons".p());
                    t.live()
                },
                unique_ptr::new_move(reasons.p()),
            );
        }
        rt::scoped!(unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>, protocol_call_frames = unique_ptr::<VectorCallFrame, default_delete<VectorCallFrame>>::new());
        rt::object!(DispatchResponse, response = self.current_call_frames(protocol_call_frames.p()));
        if !response.is_success() {
            protocol_call_frames.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>>(
                    VectorCallFrame::new(),
                ))
                .0,
            ));
        }
        self.m_frontend.paused(
            unique_ptr::new_move(protocol_call_frames.p()),
            break_reason,
            unique_ptr::new_move(break_aux_data.p()),
            UniquePtrString16Vector::new_move(hit_breakpoint_ids.p()),
            self.current_async_stack_trace(),
            self.current_external_stack_trace(),
            unique_ptr::new(),
        );
    }

    pub unsafe fn did_continue(&self) {
        self.m_frontend.resumed();
        self.m_frontend.flush();
    }

    pub unsafe fn break_program(
        &self,
        break_reason: Ptr<String16>,
        mut data: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        let _data = rt::guard(data.p());
        if !self.enabled() || self.m_skip_all_pauses || !self.m_debugger.can_break_program() {
            return;
        }
        rt::scoped!(vector<PairString16, allocator<PairString16>>, current_scheduled_reason = vector::<PairString16, allocator<PairString16>>::new());
        current_scheduled_reason.swap(self.m_break_reason.p());
        self.push_break_details(break_reason, unique_ptr::new_move(data.p()));
        let context_group_id = self.m_session.context_group_id();
        let session_id = self.m_session.session_id();
        let inspector = self.m_inspector;
        self.m_debugger.break_program(context_group_id);
        // Check that session and |this| are still around.
        if inspector.session_by_id(context_group_id, session_id).is_null() {
            return;
        }
        if !self.enabled() {
            return;
        }
        self.pop_break_details();
        self.m_break_reason.swap(current_scheduled_reason.p());
        if !self.m_break_reason.empty() {
            self.m_debugger.set_pause_on_next_call(true, self.m_session.context_group_id());
        }
    }

    pub unsafe fn set_breakpoint_for(
        &self,
        function: Local<Function>,
        condition: Local<String>,
        source: BreakpointSource,
    ) {
        rt::object!(
            String16,
            breakpoint_id = generate_breakpoint_id(
                if matches!(source, BreakpointSource::DebugCommandBreakpointSource) {
                    breakpoint_type::DEBUG_COMMAND
                } else {
                    breakpoint_type::MONITOR_COMMAND
                },
                function
            )
        );
        if !eq(
            self.m_breakpoint_id_to_debugger_breakpoint_ids.find_mut(breakpoint_id),
            self.m_breakpoint_id_to_debugger_breakpoint_ids.end_mut(),
        ) {
            return;
        }
        self.set_breakpoint_impl(breakpoint_id, function, condition);
    }

    pub unsafe fn remove_breakpoint_for(&self, function: Local<Function>, source: BreakpointSource) {
        rt::object!(
            String16,
            breakpoint_id = generate_breakpoint_id(
                if matches!(source, BreakpointSource::DebugCommandBreakpointSource) {
                    breakpoint_type::DEBUG_COMMAND
                } else {
                    breakpoint_type::MONITOR_COMMAND
                },
                function
            )
        );
        rt::scoped!(VectorV8DebuggerScriptSharedPtr, scripts = VectorV8DebuggerScriptSharedPtr::new());
        self.remove_breakpoint_impl(breakpoint_id, scripts.p());
    }

    pub unsafe fn reset(&self) {
        if !self.enabled() {
            return;
        }
        self.m_blackboxed_positions.clear();
        self.reset_blackboxed_state_cache();
        self.m_skip_list.clear();
        self.m_enter_ranges.clear();
        self.m_scripts.clear();
        self.m_cached_scripts.clear::<5, 5>();
        self.m().m_cached_script_size = 0;
        self.m_debugger.all_async_tasks_canceled();
        self.m_blackboxed_execution_contexts.clear_string16();
    }

    pub unsafe fn script_collected(&self, script: Ptr<V8DebuggerScript>) {
        // DCHECK_NE(m_scripts.find(script->scriptId()), m_scripts.end());
        rt::scoped!(vector<u8, allocator<u8>>, bytecode = vector::<u8, allocator<u8>>::new());
        {
            rt::object!(Maybe<vector<u8, allocator<u8>>>, t = script.get_wasm_bytecode(usize::MAX));
            IGNORE_STATIC.p().assign(Ptr::to(&mut t.move_to(bytecode.p())));
        }
        {
            let mut cached_script = rt::room!(CachedScript);
            cached_script.script_id = String16::new_copy(script.script_id());
            script.source(cached_script.source.p(), 0, (2147483647u32 * 2 + 1) as usize);
            cached_script.bytecode = vector::new_move(bytecode.p());
            let _cached_script = rt::guard(cached_script.p());
            self.m().m_cached_script_size = self.m_cached_script_size.wrapping_add(cached_script.size());
            self.m_cached_scripts.push_back::<5>(cached_script.p());
            self.m_scripts.erase_value_3(script.script_id());
        }
        while self.m_cached_script_size > self.m_max_script_cache_size {
            let mut cached_script = self.m_cached_scripts.front::<5>();
            rt::dcheck!(self.m_cached_script_size >= cached_script.size());
            self.m().m_cached_script_size = self.m_cached_script_size.wrapping_sub(cached_script.size());
            self.m_cached_scripts.pop_front::<5>();
        }
    }

    pub unsafe fn get_script_by_id(
        &self,
        script_id: Ptr<String16>,
        p2: Ptr<DisallowGarbageCollectionScope>,
    ) -> Ptr<V8DebuggerScript> {
        let it = self.m_scripts.find_mut(script_id);
        if eq(it, self.m_scripts.end_mut()) {
            return Ptr::null();
        }
        it.second.get()
    }

    /// Validates {ranges} and converts them into a map from script id to sorted
    /// range boundaries (see isWithinOneRange) in {result}.
    pub unsafe fn process_location_ranges(
        &self,
        ret: Ptr<DispatchResponse>,
        ranges: Ptr<VectorLocationRange>,
        result: Ptr<UnorderedMapI32Pair>,
    ) {
        rt::scoped!(UnorderedMapI32Pair, skip_list_init = UnorderedMapI32Pair::new());
        for range in rt::each(ranges.begin_mut().__i, ranges.end_mut().__i) {
            let start = range.get_start();
            let end = range.get_end();
            rt::object!(String16, mut script_id = range.get_script_id());
            let it = self.m_scripts.find_mut(script_id.p());
            if eq(it, self.m_scripts.end_mut()) {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"No script with passed id.".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            is_valid_position(ret, start);
            let _res = rt::guard(ret);
            if ret.is_error() {
                core::mem::forget(_res);
                return;
            }
            {
                rt::object!(DispatchResponse, t = is_valid_position(end));
                ret.assign_move(t);
            }
            if ret.is_error() {
                core::mem::forget(_res);
                return;
            }
            skip_list_init
                .index_copy(script_id.p())
                .emplace_back_with_2_args::<i32, i32, _, _>(start.get_line_number(), start.get_column_number());
            skip_list_init
                .index_copy(script_id.p())
                .emplace_back_with_2_args::<i32, i32, _, _>(end.get_line_number(), end.get_column_number());
        }
        // Verify that the skipList is sorted, and that all ranges
        // are properly defined (start comes before end).
        let begin = skip_list_init.begin_mut();
        let end = skip_list_init.end_mut();
        while !eq(begin, end) {
            {
                let skip_list_pair = begin.deref();
                is_valid_range_of_positions(ret, skip_list_pair.second.p());
                let _res = rt::guard(ret);
                if ret.is_error() {
                    core::mem::forget(_res);
                    return;
                }
            }
            begin.inc();
        }
        result.assign_move(skip_list_init.p());
        DispatchResponse::success(ret);
    }

    pub unsafe fn stop(&self) {
        {
            rt::temp!(t, DispatchResponse);
            self.disable(t.p());
            t.live();
        }
        self.m().m_enable_state = EnableState::Stopping;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_debugger_agent_impl.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
