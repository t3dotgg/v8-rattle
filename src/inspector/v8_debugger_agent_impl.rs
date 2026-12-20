// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger-agent-impl.cc, src/inspector/v8-debugger-agent-impl.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::core_::builder::Call;
use crate::experimental::redline::fast::scope::New;
use crate::gen_::src::inspector::protocol::{Debugger, Protocol};
use crate::gen_::src::inspector::protocol::Debugger::{
    ALL_UNAVAILABLE, AMBIGUOUS, ANY, ASSERT, BEFORE_SCRIPT_EXECUTION, BEFORE_SCRIPT_WITH_SOURCE_MAP_EXECUTION, Backend,
    BreakLocation, BreakLocationBuilder, CallFrame, CallFrameBuilder, DEBUGGER_STATEMENT, DEBUG_COMMAND, DebugSymbols,
    DebugSymbolsBuilder, EMBEDDED_DWARF, EXCEPTION, EXTERNAL_DWARF, Frontend, INSTRUMENTATION, JAVA_SCRIPT,
    LocationBuilder, LocationRange, NO_VARIABLES, OOM, OTHER, PROMISE_REJECTION, ResolvedBreakpoint,
    ResolvedBreakpointBuilder, SOURCE_MAP, STEP, STEP_INTO, Scope, ScopeBuilder, ScriptPosition, TYPE_ENUM_BLOCK,
    TYPE_ENUM_CALL, TYPE_ENUM_CATCH, TYPE_ENUM_CLOSURE, TYPE_ENUM_EVAL, TYPE_ENUM_GLOBAL, TYPE_ENUM_LOCAL,
    TYPE_ENUM_MODULE, TYPE_ENUM_RETURN, TYPE_ENUM_SCRIPT, TYPE_ENUM_WITH, WASM_EXPRESSION_STACK, WEB_ASSEMBLY,
    WasmDisassemblyChunk, WasmDisassemblyChunkBuilder,
};
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ListValue};
use crate::gen_::src::inspector::protocol::Runtime::{
    REMOTE_OBJECT_TYPE_ENUM_UNDEFINED, RemoteObject, RemoteObjectBuilder, StackTraceId, StackTraceIdBuilder,
};
use crate::include::v8_context::ContextScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_inspector::{
    ClientTrustLevel, SelectorType, V8InspectorClientVtable, V8StackTraceId, V8URLBreakpoint,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::String;
use crate::include::v8_value::Value;
use crate::lib::{map, utility};
use crate::lib::algorithm::{
    find_if, find_ptr___wrap_iter_4, lower_bound_with_comp_ptr___wrap_iter_2, upper_bound_with_comp,
};
use crate::lib::deque::{DequeIteratorCachedScript, deque};
use crate::lib::hash_table::{
    HashIteratorString16HashValueTypeHashNodePtr, HashNodeI32PairVector, HashNodeString16, __hash_iterator,
};
use crate::lib::iterator::{WrapIterI32PairPtr, distance_4, eq_wrap_iter, eq_wrap_iter_wrap_iter, sub_wrap_iter};
use crate::lib::map::{
    LazySynthThreeWayComparatorLocation, MapBreakpointInfo, MapDisassemblyCollectorImpl, MapLocation,
    MapValueCompareLocationVoid, __map_iterator, ne,
};
use crate::lib::memory::{
    UniquePtrBreakLocation, UniquePtrBreakLocationUniquePtrVector, UniquePtrCallArgument, UniquePtrCallFrame,
    UniquePtrCallFrameUniquePtrVector, UniquePtrDebugSymbols, UniquePtrDebugSymbolsUniquePtrVector,
    UniquePtrDictionaryValue, UniquePtrDisassemblyCollectorImpl, UniquePtrExceptionDetails, UniquePtrI32Vector,
    UniquePtrListValue, UniquePtrLocation, UniquePtrLocationRangeUniquePtrVector, UniquePtrLocationUniquePtrVector,
    UniquePtrRemoteObject_2, UniquePtrResolvedBreakpoint, UniquePtrResolvedBreakpointUniquePtrVector, UniquePtrScope,
    UniquePtrScopeIterator, UniquePtrScopeUniquePtrVector, UniquePtrScriptPositionUniquePtrVector,
    UniquePtrSearchMatchUniquePtrVector, UniquePtrStackTraceId_2, UniquePtrStackTraceIterator, UniquePtrStackTrace_2,
    UniquePtrString16ValueTypeTreeNodeLocation, UniquePtrString16Vector, UniquePtrV8DebuggerScript, UniquePtrV8Regex,
    UniquePtrV8StackTraceImpl, UniquePtrValue, UniquePtrWasmDisassemblyChunk, allocator, default_delete, make_unique,
    shared_ptr,
};
use crate::lib::optional::{
    OptionalMoveBaseBinary, OptionalMoveBaseString16, OptionalStorageBaseString16, optional, optional_2,
};
use crate::lib::span::span;
use crate::lib::string::{add_move_str, add_str_move, basic_string};
use crate::lib::tree::{
    TreeIteratorBreakpointInfo, TreeIteratorDisassemblyCollectorImpl, TreeIteratorLocation, TreeNodeBreakpointInfo,
    TreeNodeDisassemblyCollectorImpl, TreeNodeLocation,
};
use crate::lib::tuple::{IGNORE_STATIC, __ignore_type};
use crate::lib::unordered_map::{
    UnorderedMapI32PairVector, UnorderedMapI32VectorString16, UnorderedMapString16, UnorderedMapV8DebuggerScript,
    __hash_map_iterator, eq,
};
use crate::lib::unordered_set::UnorderedSetString16;
use crate::lib::utility::{PairString16Const, make_pair, make_pair_unique_ptr_move, pair};
use crate::lib::vector::{
    VectorBreakLocationAllocator, VectorBreakLocationUniquePtrAllocator, VectorCallFrame, VectorDebugSymbolsAllocator,
    VectorDebugSymbolsUniquePtrAllocator, VectorDisassemblyChunk, VectorI32Allocator, VectorI32PairAllocatorI32,
    VectorLocationRange, VectorLocationUniquePtrAllocator, VectorResolvedBreakpoint, VectorScopeUniquePtrAllocator,
    VectorScriptPosition, VectorSearchMatch_2, VectorString16Allocator, VectorString16PairAllocator,
    VectorV8DebuggerScriptSharedPtrAllocator, VectorV8DebuggerScriptUniquePtrAllocator, VectorV8URLBreakpoint,
    VectorWasmType,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::numerics::safe_conversions::{
    SATURATE_FAST_OP_IS_SUPPORTED, SaturateFastOpF64, checked_cast_i32_usize, saturated_cast,
};
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImplUnsigned;
use crate::src::base::vector::vector_of;
use crate::src::builtins::profile_data_reader::Construct;
use crate::src::common::globals::MAX_INT;
use crate::src::copies::lib::memory::make_unique_v8_regex;
use crate::src::copies::lib::utility::{make_pair_str, make_pair_string16};
use crate::src::debug::debug_interface::{
    BreakReason, DebugSymbolsType, DisallowGarbageCollectionScope, DisassemblyCollector, ExceptionBreakState,
    ExceptionType, ScopeIterator, ScopeIteratorScopeType, ScopeIteratorVariableInfo, ScopeIteratorVtable, Script,
    StackTraceIterator, disassemble, get_debugging_id, set_function_breakpoint, set_return_value,
};
use crate::src::debug::debug_stack_trace_iterator::DebugStackTraceIterator;
use crate::src::debug::interface_types::{BreakLocationType, Location};
use crate::src::inspector::crc32::compute_crc32;
use crate::src::inspector::injected_script::{
    CallFrameScope, InjectedScript, InjectedScriptContextScope, InjectedScriptScope, ObjectScope,
};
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
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, V8StackTraceImpl};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::json::convert_json_to_cbor_u16;
use crate::third_party::inspector_protocol::crdtp::protocol_core::ProtocolObject;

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
    pub m_inspector: *mut V8InspectorImpl,
    pub m_debugger: *mut V8Debugger,
    pub m_session: *mut V8InspectorSessionImpl,
    pub m_enable_state: EnableState,
    pub m_state: *mut DictionaryValue,
    pub m_frontend: Frontend,
    pub m_isolate: *mut Isolate,
    pub m_scripts: UnorderedMapV8DebuggerScript,
    pub m_breakpoint_id_to_debugger_breakpoint_ids: UnorderedMapI32VectorString16,
    pub m_debugger_breakpoint_id_to_breakpoint_id: UnorderedMapString16,
    pub m_wasm_disassemblies: MapDisassemblyCollectorImpl,
    pub m_next_wasm_disassembly_stream_id: usize,
    pub m_max_script_cache_size: usize,
    pub m_cached_script_size: usize,
    pub m_cached_scripts: deque<CachedScript>,
    pub m_break_reason: VectorString16PairAllocator,
    pub m_skip_all_pauses: bool,
    pub m_skip_all_pauses_from_embedder: bool,
    pub m_breakpoints_active: bool,
    pub m_instrumentation_finished: bool,
    pub m_skip_anonymous_scripts: bool,
    pub m_blackbox_pattern: UniquePtrV8Regex,
    pub m_blackboxed_positions: UnorderedMapI32PairVector,
    pub m_skip_list: UnorderedMapI32PairVector,
    pub m_enter_ranges: UnorderedMapI32PairVector,
    pub m_blackboxed_execution_contexts: UnorderedSetString16,
    pub m_url_breakpoints: MapBreakpointInfo,
}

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
    pub bytecode: VectorWasmType,
}

impl CachedScript {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        String16::length(&raw const (*this).source)
            .wrapping_mul(size_of::<u16>())
            .wrapping_add(VectorWasmType::size(&raw const (*this).bytecode))
    }
}

impl rt::Destroy for CachedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut CachedScript) { CachedScript::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakpointInfo {
    pub line_number: i32,
    pub column_number: optional<i32>,
    pub breakpoint_type: BreakpointType,
    pub selector: String16,
    pub condition: String16,
}

impl rt::Destroy for BreakpointInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakpointInfo) { BreakpointInfo::destroy(this) }
}

impl V8DebuggerAgentImpl {
    #[inline]
    pub unsafe fn enabled(this: *const Self) -> bool { matches!((*this).m_enable_state, EnableState::Enabled) }

    #[inline]
    pub unsafe fn instrumentation_finished(this: *mut Self) -> bool { (*this).m_instrumentation_finished }
}

impl CachedScript {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        String16::construct_move(&raw mut (*this).script_id, &raw mut (*p1).script_id);
        String16::construct_move(&raw mut (*this).source, &raw mut (*p1).source);
        (*this).bytecode = VectorWasmType::new_move(&raw mut (*p1).bytecode);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorWasmType::destroy(&raw mut (*this).bytecode);
        String16::destroy(&raw mut (*this).source);
        String16::destroy(&raw mut (*this).script_id);
    }
}

impl BreakpointInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).column_number = optional::<i32>::new_2();
        String16::construct(&raw mut (*this).selector);
        String16::construct(&raw mut (*this).condition);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).line_number = (*p1).line_number;
        (*this).column_number = (*p1).column_number;
        (*this).breakpoint_type = (*p1).breakpoint_type;
        String16::assign_move(&raw mut (*this).selector, &raw mut (*p1).selector);
        String16::assign_move(&raw mut (*this).condition, &raw mut (*p1).condition);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        String16::destroy(&raw mut (*this).condition);
        String16::destroy(&raw mut (*this).selector);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerAgentImplVtable {
    pub destroy: unsafe fn(*mut V8DebuggerAgentImpl),
    pub delete: unsafe fn(*mut V8DebuggerAgentImpl),
    pub continue_to_location: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        usize,
        *mut optional_2<String16, OptionalMoveBaseString16>,
    ),
    pub disable: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl),
    pub enable: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, optional<f64>, *mut String16),
    pub evaluate_on_call_frame: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *const String16,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        u16,
        u16,
        u16,
        u16,
        u16,
        optional<f64>,
        usize,
        *mut UniquePtrRemoteObject_2,
        *mut UniquePtrExceptionDetails,
    ),
    pub get_possible_breakpoints: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        usize,
        usize,
        u16,
        *mut UniquePtrBreakLocationUniquePtrVector,
    ),
    pub get_script_source: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *mut String16,
        *mut optional_2<Binary, OptionalMoveBaseBinary>,
    ),
    pub disassemble_wasm_module: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        *mut i32,
        *mut UniquePtrI32Vector,
        *mut UniquePtrWasmDisassemblyChunk,
    ),
    pub next_wasm_disassembly_chunk:
        unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16, *mut UniquePtrWasmDisassemblyChunk),
    pub get_wasm_bytecode: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16, *mut Binary),
    pub get_stack_trace: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize, *mut UniquePtrStackTrace_2),
    pub pause: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl),
    pub pause_on_async_call: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize),
    pub remove_breakpoint: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16),
    pub restart_frame: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        *mut UniquePtrCallFrameUniquePtrVector,
        *mut UniquePtrStackTrace_2,
        *mut UniquePtrStackTraceId_2,
    ),
    pub resume: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, u16),
    pub search_in_content: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *const String16,
        u16,
        u16,
        *mut UniquePtrSearchMatchUniquePtrVector,
    ),
    pub set_async_call_stack_depth: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, i32),
    pub set_blackbox_execution_contexts: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize),
    pub set_blackbox_patterns: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize, u16),
    pub set_blackboxed_ranges: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16, usize),
    pub set_breakpoint: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        usize,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        *mut String16,
        *mut UniquePtrLocation,
    ),
    pub set_instrumentation_breakpoint:
        unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16, *mut String16),
    pub set_breakpoint_by_url: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        i32,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        usize,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        *const String16,
        *mut String16,
        *mut UniquePtrLocationUniquePtrVector,
    ),
    pub set_breakpoint_on_function_call: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *mut optional_2<String16, OptionalMoveBaseString16>,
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
        *mut UniquePtrCallFrameUniquePtrVector,
        *mut optional<bool>,
        *mut UniquePtrStackTrace_2,
        *mut UniquePtrStackTraceId_2,
        *mut String16,
        *mut UniquePtrExceptionDetails,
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
        type_info: std::ptr::null(),
        slots: V8DebuggerAgentImplVtable {
            destroy: V8DebuggerAgentImpl::destroy,
            delete: |p0| unsafe {
                V8DebuggerAgentImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            continue_to_location: |p0, p1, p2, p3| unsafe {
                V8DebuggerAgentImpl::continue_to_location(p0, p1, rt::same_bytes(p2), p3)
            },
            disable: V8DebuggerAgentImpl::disable,
            enable: V8DebuggerAgentImpl::enable,
            evaluate_on_call_frame: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13| unsafe {
                V8DebuggerAgentImpl::evaluate_on_call_frame(
                    p0,
                    p1,
                    p2,
                    p3,
                    p4,
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                    rt::same_bytes(p7),
                    rt::same_bytes(p8),
                    rt::same_bytes(p9),
                    p10,
                    rt::same_bytes(p11),
                    p12,
                    p13,
                )
            },
            get_possible_breakpoints: |p0, p1, p2, p3, p4, p5| unsafe {
                V8DebuggerAgentImpl::get_possible_breakpoints(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    p5,
                )
            },
            get_script_source: V8DebuggerAgentImpl::get_script_source,
            disassemble_wasm_module: V8DebuggerAgentImpl::disassemble_wasm_module,
            next_wasm_disassembly_chunk: V8DebuggerAgentImpl::next_wasm_disassembly_chunk,
            get_wasm_bytecode: V8DebuggerAgentImpl::get_wasm_bytecode,
            get_stack_trace: |p0, p1, p2, p3| unsafe {
                V8DebuggerAgentImpl::get_stack_trace(p0, p1, rt::same_bytes(p2), p3)
            },
            pause: V8DebuggerAgentImpl::pause,
            pause_on_async_call: |p0, p1, p2| unsafe {
                V8DebuggerAgentImpl::pause_on_async_call(p0, p1, rt::same_bytes(p2))
            },
            remove_breakpoint: V8DebuggerAgentImpl::remove_breakpoint,
            restart_frame: V8DebuggerAgentImpl::restart_frame,
            resume: |p0, p1, p2| unsafe { V8DebuggerAgentImpl::resume(p0, p1, rt::same_bytes(p2)) },
            search_in_content: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                V8DebuggerAgentImpl::search_in_content(p0, p1, p2, p3, rt::same_bytes(p4), rt::same_bytes(p5), p6)
            },
            set_async_call_stack_depth: V8DebuggerAgentImpl::set_async_call_stack_depth,
            set_blackbox_execution_contexts: |p0, p1, p2| unsafe {
                V8DebuggerAgentImpl::set_blackbox_execution_contexts(p0, p1, rt::same_bytes(p2))
            },
            set_blackbox_patterns: |p0, p1, p2, p3| unsafe {
                V8DebuggerAgentImpl::set_blackbox_patterns(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3))
            },
            set_blackboxed_ranges: |p0, p1, p2, p3| unsafe {
                V8DebuggerAgentImpl::set_blackboxed_ranges(p0, p1, p2, rt::same_bytes(p3))
            },
            set_breakpoint: |p0, p1, p2, p3, p4, p5| unsafe {
                V8DebuggerAgentImpl::set_breakpoint(p0, p1, rt::same_bytes(p2), p3, p4, p5)
            },
            set_instrumentation_breakpoint: V8DebuggerAgentImpl::set_instrumentation_breakpoint,
            set_breakpoint_by_url: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10| unsafe {
                V8DebuggerAgentImpl::set_breakpoint_by_url(p0, p1, p2, p3, p4, p5, rt::same_bytes(p6), p7, p8, p9, p10)
            },
            set_breakpoint_on_function_call: V8DebuggerAgentImpl::set_breakpoint_on_function_call,
            set_breakpoints_active: V8DebuggerAgentImpl::set_breakpoints_active,
            set_pause_on_exceptions: V8DebuggerAgentImpl::set_pause_on_exceptions,
            set_return_value: |p0, p1, p2| unsafe { V8DebuggerAgentImpl::set_return_value(p0, p1, rt::same_bytes(p2)) },
            set_script_source: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11| unsafe {
                V8DebuggerAgentImpl::set_script_source(
                    p0,
                    p1,
                    p2,
                    p3,
                    rt::same_bytes(p4),
                    rt::same_bytes(p5),
                    p6,
                    p7,
                    p8,
                    p9,
                    p10,
                    p11,
                )
            },
            set_skip_all_pauses: V8DebuggerAgentImpl::set_skip_all_pauses,
            set_variable_value: |p0, p1, p2, p3, p4, p5| unsafe {
                V8DebuggerAgentImpl::set_variable_value(p0, p1, p2, p3, rt::same_bytes(p4), p5)
            },
            step_into: |p0, p1, p2, p3| unsafe {
                V8DebuggerAgentImpl::step_into(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3))
            },
            step_out: V8DebuggerAgentImpl::step_out,
            step_over: |p0, p1, p2, p3| unsafe {
                V8DebuggerAgentImpl::step_over(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },));

impl ConstructCopy<*mut CachedScript, 0, (), (), (), (), (), (), (), (), (), (), 0> for CachedScript {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { CachedScript::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for CachedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CachedScript::destroy(this) }
}

impl Construct for BreakpointInfo {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { BreakpointInfo::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for BreakpointInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BreakpointInfo::destroy(this) }
}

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
    ret: *mut String16,
    type_: BreakpointType,
    script_selector: *const String16,
    line_number: i32,
    column_number: i32,
) {
    rt::object!(builder = String16Builder::construct());
    String16Builder::append_number(builder, type_);
    String16Builder::append_i8(builder, b':' as i8);
    String16Builder::append_number(builder, line_number);
    String16Builder::append_i8(builder, b':' as i8);
    String16Builder::append_number(builder, column_number);
    String16Builder::append_i8(builder, b':' as i8);
    String16Builder::append(builder, script_selector);
    String16Builder::to_string(ret, builder);
}

pub unsafe fn generate_breakpoint_id(ret: *mut String16, type_: BreakpointType, function: Local<Function>) {
    rt::object!(builder = String16Builder::construct());
    String16Builder::append_number(builder, type_);
    String16Builder::append_i8(builder, b':' as i8);
    String16Builder::append_number(builder, get_debugging_id(function));
    String16Builder::to_string(ret, builder);
}

pub unsafe fn generate_instrumentation_breakpoint_id(ret: *mut String16, instrumentation: *const String16) {
    rt::object!(builder = String16Builder::construct());
    String16Builder::append_number(builder, breakpoint_type::INSTRUMENTATION_BREAKPOINT);
    String16Builder::append_i8(builder, b':' as i8);
    String16Builder::append(builder, instrumentation);
    String16Builder::to_string(ret, builder);
}

pub unsafe fn parse_breakpoint_id(
    breakpoint_id: *const String16,
    type_: *mut BreakpointType,
    script_selector: *mut String16,
    line_number: *mut i32,
    column_number: *mut i32,
) -> bool {
    let type_line_separator = String16::find_u16(breakpoint_id, b':' as u16, 0);
    if type_line_separator == String16::NOT_FOUND {
        return false;
    }
    let raw_type: i32 = {
        rt::temp!(t, String16);
        String16::substring(t.p(), breakpoint_id, 0, type_line_separator);
        String16::to_integer(t.live(), std::ptr::null_mut::<bool>())
    };
    if raw_type < breakpoint_type::BY_URL || raw_type > breakpoint_type::INSTRUMENTATION_BREAKPOINT {
        return false;
    }
    if !type_.is_null() {
        *type_ = raw_type;
    }
    if raw_type == breakpoint_type::DEBUG_COMMAND
        || raw_type == breakpoint_type::MONITOR_COMMAND
        || raw_type == breakpoint_type::BREAKPOINT_AT_ENTRY
        || raw_type == breakpoint_type::INSTRUMENTATION_BREAKPOINT
    {
        // The script and source position are not encoded in this case.
        return true;
    }
    let line_column_separator = String16::find_u16(breakpoint_id, b':' as u16, type_line_separator + 1);
    if line_column_separator == String16::NOT_FOUND {
        return false;
    }
    let column_selector_separator = String16::find_u16(breakpoint_id, b':' as u16, line_column_separator + 1);
    if column_selector_separator == String16::NOT_FOUND {
        return false;
    }
    if !script_selector.is_null() {
        {
            rt::temp!(t, String16);
            String16::substring(t.p(), breakpoint_id, column_selector_separator + 1, (2147483647u32 * 2 + 1) as usize);
            String16::assign_move(script_selector, t.live());
        }
    }
    if !line_number.is_null() {
        {
            rt::temp!(t, String16);
            String16::substring(
                t.p(),
                breakpoint_id,
                type_line_separator + 1,
                line_column_separator.wrapping_sub(type_line_separator).wrapping_sub(1),
            );
            *line_number = String16::to_integer(t.live(), std::ptr::null_mut::<bool>());
        }
    }
    if !column_number.is_null() {
        {
            rt::temp!(t, String16);
            String16::substring(
                t.p(),
                breakpoint_id,
                line_column_separator + 1,
                column_selector_separator.wrapping_sub(line_column_separator).wrapping_sub(1),
            );
            *column_number = String16::to_integer(t.live(), std::ptr::null_mut::<bool>());
        }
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
    ranges: *const VectorI32PairAllocatorI32,
    start: *const Location,
    end: *const Location,
) -> bool {
    // The first boundary strictly after {start}. Its index is odd iff {start}
    // lies within [ranges[2k], ranges[2k+1]).
    let it_start_range = upper_bound_with_comp::<
        WrapIterI32PairPtr,
        pair<i32, i32>,
        Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>,
    >(
        VectorI32PairAllocatorI32::begin_const(ranges),
        VectorI32PairAllocatorI32::end_const(ranges),
        &make_pair::<i32, i32>(Location::get_line_number(start), Location::get_column_number(start)),
        Some(position_comparator_plain),
    );
    let it_end_range = lower_bound_with_comp_ptr___wrap_iter_2::<
        pair<i32, i32>,
        Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>,
    >(
        it_start_range,
        VectorI32PairAllocatorI32::end_const(ranges),
        &make_pair::<i32, i32>(Location::get_line_number(end), Location::get_column_number(end)),
        Some(position_comparator_plain),
    );
    eq_wrap_iter_wrap_iter::<pair<i32, i32>>(it_start_range, it_end_range)
        && distance_4::<WrapIterI32PairPtr, *const pair<i32, i32>>(
            VectorI32PairAllocatorI32::begin_const(ranges),
            it_start_range,
        ) % 2
            != 0
}

pub unsafe fn breakpoint_hint(
    script: *const V8DebuggerScript,
    breakpoint_line_number: i32,
    breakpoint_column_number: i32,
    actual_line_number: i32,
    actual_column_number: i32,
) -> UniquePtrDictionaryValue {
    let mut actual_offset: i32 = 0;
    let mut breakpoint_offset: i32 = 0;
    if !Maybe::<i32>::to(
        &V8DebuggerScript::offset(script, actual_line_number, actual_column_number),
        &raw mut actual_offset,
    ) || !Maybe::<i32>::to(
        &V8DebuggerScript::offset(script, breakpoint_line_number, breakpoint_column_number),
        &raw mut breakpoint_offset,
    ) {
        return UniquePtrDictionaryValue::new();
    }
    let mut hint_object = DictionaryValue::create();
    let _hint_object = rt::guard(&raw mut hint_object);
    rt::object!(
        String16,
        raw_hint = V8DebuggerScript::source(script, actual_offset as usize, BREAKPOINT_HINT_MAX_LENGTH)
    );
    let offset_and_length = String16::get_trimmed_offset_and_length(raw_hint);
    let mut hint = rt::room!(String16);
    String16::substring(&raw mut hint, raw_hint, offset_and_length.first, offset_and_length.second);
    let _hint = rt::guard(&raw mut hint);
    let mut i: usize = 0;
    while i < String16::length(&raw const hint) {
        if String16::index(&raw const hint, i) == 13
            || String16::index(&raw const hint, i) == b'\n' as u16
            || String16::index(&raw const hint, i) == b';' as u16
        {
            {
                rt::temp!(t, String16);
                String16::substring(t.p(), &raw const hint, 0, i);
                String16::assign_move(&raw mut hint, t.live());
            }
            break;
        }
        i += 1;
    }
    {
        rt::temp!(t, String16);
        DictionaryValue::set_string(
            hint_object.arrow(),
            {
                String16::construct_from_str(t.p(), BREAKPOINT_HINT_TEXT.p() as *const i8);
                t.live()
            },
            &raw const hint,
        );
    }
    // Also store the hash of the text between the requested breakpoint location
    // and the actual breakpoint location. If we see the same prefix text next
    // time, we will keep the breakpoint at the same location (so that
    // breakpoints do not slide around on reloads without any edits).
    if breakpoint_offset <= actual_offset {
        let length = (actual_offset.wrapping_sub(breakpoint_offset) as usize).wrapping_add(offset_and_length.first);
        rt::object!(String16, prefix = V8DebuggerScript::source(script, breakpoint_offset as usize, length));
        let crc32 = compute_crc32(prefix);
        {
            rt::temp!(t, String16);
            DictionaryValue::set_integer(
                hint_object.arrow(),
                {
                    String16::construct_from_str(t.p(), BREAKPOINT_HINT_PREFIX_HASH.p() as *const i8);
                    t.live()
                },
                crc32,
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_integer(
                hint_object.arrow(),
                {
                    String16::construct_from_str(t.p(), BREAKPOINT_HINT_PREFIX_LENGTH.p() as *const i8);
                    t.live()
                },
                checked_cast_i32_usize(length),
            );
        }
    }
    core::mem::forget(_hint_object);
    hint_object
}

pub unsafe fn adjust_breakpoint_location(
    script: *const V8DebuggerScript,
    hint_object: *const DictionaryValue,
    line_number: *mut i32,
    column_number: *mut i32,
) {
    if *line_number < V8DebuggerScript::start_line(script) || *line_number > V8DebuggerScript::end_line(script) {
        return;
    }
    if *line_number == V8DebuggerScript::start_line(script) && *column_number < V8DebuggerScript::start_column(script) {
        return;
    }
    if *line_number == V8DebuggerScript::end_line(script) && V8DebuggerScript::end_column(script) < *column_number {
        return;
    }
    let mut source_offset: i32 = 0;
    if !Maybe::<i32>::to(&V8DebuggerScript::offset(script, *line_number, *column_number), &raw mut source_offset) {
        return;
    }
    let mut prefix_length: i32 = 0;
    {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), BREAKPOINT_HINT_PREFIX_LENGTH.p() as *const i8);
        DictionaryValue::get_integer(hint_object, t.live(), &raw mut prefix_length);
    }
    rt::object!(hint = String16::construct());
    if {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), BREAKPOINT_HINT_TEXT.p() as *const i8);
        !DictionaryValue::get_string(hint_object, t.live(), hint) || String16::is_empty(hint)
    } {
        return;
    }
    let search_region_offset = (source_offset as isize - BREAKPOINT_HINT_MAX_SEARCH_OFFSET).max(0);
    let offset = (source_offset as isize).wrapping_sub(search_region_offset) as usize;
    let search_region_size = offset.wrapping_add(
        BREAKPOINT_HINT_MAX_SEARCH_OFFSET.max((prefix_length as usize).wrapping_add(String16::length(hint)) as isize)
            as usize,
    );
    rt::object!(
        String16,
        search_area = V8DebuggerScript::source(script, search_region_offset as usize, search_region_size)
    );
    // Let us see if the breakpoint hint text appears at the same location
    // as before, with the same prefix text in between. If yes, then we just use
    // that position.
    let mut prefix_hash: i32 = 0;
    if {
        rt::temp!(t, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_3, String16);
        String16::construct_from_str(t.p(), BREAKPOINT_HINT_PREFIX_HASH.p() as *const i8);
        DictionaryValue::get_integer(hint_object, t.live(), &raw mut prefix_hash)
            && offset.wrapping_add(prefix_length as usize).wrapping_add(String16::length(hint))
                <= String16::length(search_area)
            && String16::eq(
                {
                    String16::substring(
                        t_2.p(),
                        search_area,
                        offset.wrapping_add(prefix_length as usize),
                        String16::length(hint),
                    );
                    t_2.live()
                },
                hint,
            )
            && compute_crc32({
                String16::substring(t_3.p(), search_area, offset, prefix_length as usize);
                t_3.live()
            }) == prefix_hash
    } {
        let hint_position = V8DebuggerScript::location(
            script,
            (search_region_offset as i32).wrapping_add(offset as i32).wrapping_add(prefix_length),
        );
        *line_number = Location::get_line_number(&raw const hint_position);
        *column_number = Location::get_column_number(&raw const hint_position);
        return;
    }
    let next_match = String16::find(search_area, hint, offset);
    let prev_match = String16::reverse_find(search_area, hint, offset);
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
    let hint_position = V8DebuggerScript::location(script, best_match as i32);
    if Location::is_empty(&raw const hint_position) {
        return;
    }
    *line_number = Location::get_line_number(&raw const hint_position);
    *column_number = Location::get_column_number(&raw const hint_position);
}

pub unsafe fn break_location_type(ret: *mut String16, type_: BreakLocationType) {
    match type_ {
        BreakLocationType::CallBreakLocation => {
            String16::construct_from_str(ret, *TYPE_ENUM_CALL.p());
        }
        BreakLocationType::ReturnBreakLocation => {
            String16::construct_from_str(ret, *TYPE_ENUM_RETURN.p());
        }
        BreakLocationType::DebuggerStatementBreakLocation => {
            String16::construct_from_str(ret, *DEBUGGER_STATEMENT.p());
        }
        BreakLocationType::CommonBreakLocation => {
            String16::construct(ret);
        }
    }
}

pub unsafe fn scope_type(ret: *mut String16, type_: ScopeIteratorScopeType) {
    match type_ {
        ScopeIteratorScopeType::ScopeTypeGlobal => {
            String16::construct_from_str(ret, *TYPE_ENUM_GLOBAL.p());
        }
        ScopeIteratorScopeType::ScopeTypeLocal => {
            String16::construct_from_str(ret, *TYPE_ENUM_LOCAL.p());
        }
        ScopeIteratorScopeType::ScopeTypeWith => {
            String16::construct_from_str(ret, *TYPE_ENUM_WITH.p());
        }
        ScopeIteratorScopeType::ScopeTypeClosure => {
            String16::construct_from_str(ret, *TYPE_ENUM_CLOSURE.p());
        }
        ScopeIteratorScopeType::ScopeTypeCatch => {
            String16::construct_from_str(ret, *TYPE_ENUM_CATCH.p());
        }
        ScopeIteratorScopeType::ScopeTypeBlock => {
            String16::construct_from_str(ret, *TYPE_ENUM_BLOCK.p());
        }
        ScopeIteratorScopeType::ScopeTypeScript => {
            String16::construct_from_str(ret, *TYPE_ENUM_SCRIPT.p());
        }
        ScopeIteratorScopeType::ScopeTypeEval => {
            String16::construct_from_str(ret, *TYPE_ENUM_EVAL.p());
        }
        ScopeIteratorScopeType::ScopeTypeModule => {
            String16::construct_from_str(ret, *TYPE_ENUM_MODULE.p());
        }
        ScopeIteratorScopeType::ScopeTypeWasmExpressionStack => {
            String16::construct_from_str(ret, *WASM_EXPRESSION_STACK.p());
        }
    }
}

pub unsafe fn build_scopes(
    ret: *mut DispatchResponse,
    isolate: *mut Isolate,
    iterator: *mut ScopeIterator,
    injected_script: *mut InjectedScript,
    scopes: *mut UniquePtrScopeUniquePtrVector,
) {
    UniquePtrScopeUniquePtrVector::assign_move_vector_unique_ptr_move(
        scopes,
        &mut rt::scoped(make_unique::<VectorScopeUniquePtrAllocator>(VectorScopeUniquePtrAllocator::new())).0,
    );
    if injected_script.is_null() {
        DispatchResponse::success(ret);
        return;
    }
    if ((**(iterator as *const *const ScopeIteratorVtable)).done)(iterator) {
        DispatchResponse::success(ret);
        return;
    }
    while !((**(iterator as *const *const ScopeIteratorVtable)).done)(iterator) {
        {
            rt::scoped!(UniquePtrRemoteObject_2, object = UniquePtrRemoteObject_2::new());
            {
                rt::temp!(t, String16);
                rt::temp!(t_3, WrapOptions);
                rt::temp!(t_2, WrapOptions);
                InjectedScript::wrap_object(
                    ret,
                    injected_script,
                    Local::<Value>::from_local_object(
                        ((**(iterator as *const *const ScopeIteratorVtable)).get_object)(iterator),
                    ),
                    {
                        String16::construct_from_str(t.p(), BACKTRACE_OBJECT_GROUP.p() as *const i8);
                        t.live()
                    },
                    {
                        WrapOptions::construct_move(t_2.p(), {
                            *t_3.p() = WrapOptions {
                                mode: WrapMode::IdOnly,
                                serialization_options: WrapSerializationOptions {
                                    max_depth: MAX_INT,
                                    additional_parameters: Global::<Object>::new(),
                                },
                            };
                            t_3.live()
                        });
                        t_2.live()
                    },
                    &raw mut object,
                );
            }
            let _result = rt::guard(ret);
            if !DispatchResponse::is_success(ret) {
                core::mem::forget(_result);
                return;
            }
            rt::scoped!(
                UniquePtrScope,
                scope = {
                    rt::temp!(t, ScopeBuilder<0>);
                    rt::temp!(t_2, String16);
                    *t.p() = Scope::create();
                    ScopeBuilder::<6>::build(ScopeBuilder::<2>::set_object(
                        ScopeBuilder::<0>::set_type(t.live(), {
                            scope_type(
                                t_2.p(),
                                ScopeIteratorScopeType::scope_type(((**(iterator
                                    as *const *const ScopeIteratorVtable))
                                    .get_type)(
                                    iterator
                                )),
                            );
                            t_2.live()
                        }),
                        UniquePtrRemoteObject_2::new_move(&raw mut object),
                    ))
                }
            );
            rt::object!(
                String16,
                name = to_protocol_string_with_type_check(
                    isolate,
                    ((**(iterator as *const *const ScopeIteratorVtable)).get_function_debug_name)(iterator)
                )
            );
            if !String16::is_empty(name) {
                Scope::set_name(scope.arrow(), name);
            }
            if ((**(iterator as *const *const ScopeIteratorVtable)).has_location_info)(iterator) {
                rt::object!(
                    script_id = String16::from_integer(
                        ((**(iterator as *const *const ScopeIteratorVtable)).get_script_id)(iterator)
                    )
                );
                let start: Location =
                    ((**(iterator as *const *const ScopeIteratorVtable)).get_start_location)(iterator);
                Scope::set_start_location(
                    scope.arrow(),
                    LocationBuilder::<6>::build(LocationBuilder::<6>::set_column_number(
                        LocationBuilder::<2>::set_line_number(
                            LocationBuilder::<0>::set_script_id(
                                &mut rt::scoped(Debugger::Location::create()).0,
                                script_id,
                            ),
                            Location::get_line_number(&raw const start),
                        ),
                        Location::get_column_number(&raw const start),
                    )),
                );
                let end: Location = ((**(iterator as *const *const ScopeIteratorVtable)).get_end_location)(iterator);
                Scope::set_end_location(
                    scope.arrow(),
                    LocationBuilder::<6>::build(LocationBuilder::<6>::set_column_number(
                        LocationBuilder::<2>::set_line_number(
                            LocationBuilder::<0>::set_script_id(
                                &mut rt::scoped(Debugger::Location::create()).0,
                                script_id,
                            ),
                            Location::get_line_number(&raw const end),
                        ),
                        Location::get_column_number(&raw const end),
                    )),
                );
            }
            match ScopeIteratorVariableInfo::variable_info(
                ((**(iterator as *const *const ScopeIteratorVtable)).get_variable_info)(iterator)
            ) {
                ScopeIteratorVariableInfo::Empty => {
                    rt::temp!(t, String16);
                    Scope::set_empty_reason(scope.arrow(), {
                        String16::construct_from_str(t.p(), *NO_VARIABLES.p());
                        t.live()
                    });
                }
                ScopeIteratorVariableInfo::AllUnavailable => {
                    rt::temp!(t, String16);
                    Scope::set_empty_reason(scope.arrow(), {
                        String16::construct_from_str(t.p(), *ALL_UNAVAILABLE.p());
                        t.live()
                    });
                }
                ScopeIteratorVariableInfo::Available => {}
            }
            VectorScopeUniquePtrAllocator::emplace_back_13::<*mut UniquePtrScope>((*scopes).arrow(), &raw mut scope);
        }
        ((**(iterator as *const *const ScopeIteratorVtable)).advance)(iterator);
    }
    DispatchResponse::success(ret);
}

pub unsafe fn get_or_create_object(object: *mut DictionaryValue, key: *const String16) -> *mut DictionaryValue {
    let mut value = DictionaryValue::get_object(object, key);
    if !value.is_null() {
        return value;
    }
    rt::scoped!(UniquePtrDictionaryValue, new_dictionary = DictionaryValue::create());
    value = new_dictionary.get();
    DictionaryValue::set_object(object, key, UniquePtrDictionaryValue::new_move(&raw mut new_dictionary));
    value
}

pub unsafe fn is_valid_position(ret: *mut DispatchResponse, position: *mut ScriptPosition) {
    if ScriptPosition::get_line_number(position) < 0 {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"Position missing 'line' or 'line' < 0.".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::server_error(ret, t.live());
        }
        return;
    }
    if ScriptPosition::get_column_number(position) < 0 {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"Position missing 'column' or 'column' < 0.".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::server_error(ret, t.live());
        }
        return;
    }
    DispatchResponse::success(ret);
}

pub unsafe fn is_valid_range_of_positions(ret: *mut DispatchResponse, positions: *const VectorI32PairAllocatorI32) {
    let mut i: usize = 1;
    while i < VectorI32PairAllocatorI32::size(positions) {
        'next: {
            if (*VectorI32PairAllocatorI32::index_const(positions, i.wrapping_sub(1))).first
                < (*VectorI32PairAllocatorI32::index_const(positions, i)).first
            {
                break 'next;
            }
            if (*VectorI32PairAllocatorI32::index_const(positions, i.wrapping_sub(1))).first
                == (*VectorI32PairAllocatorI32::index_const(positions, i)).first
                && (*VectorI32PairAllocatorI32::index_const(positions, i.wrapping_sub(1))).second
                    < (*VectorI32PairAllocatorI32::index_const(positions, i)).second
            {
                break 'next;
            }
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Input positions array is not sorted or contains duplicate values.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        i += 1;
    }
    DispatchResponse::success(ret);
}

pub unsafe fn hit_break_reason_encoded_as_other(break_reasons: EnumSet<BreakReason>) -> bool {
    // The listed break reasons are not explicitly encoded in CDP when
    // reporting the break. They are summarized as 'other'.
    let other_break_reasons = EnumSet::<BreakReason, i32> { bits: 161, _of: std::marker::PhantomData };
    break_reasons.contains_any(other_break_reasons)
}

impl BreakpointInfo {
    pub unsafe fn from_url_breakpoint(ret: *mut Self, info: *const V8URLBreakpoint) {
        let type_: BreakpointType = match (*info).selector_type {
            SelectorType::Url => breakpoint_type::BY_URL,
            SelectorType::UrlRegex => breakpoint_type::BY_URL_REGEX,
            SelectorType::ScriptHash => breakpoint_type::BY_SCRIPT_HASH,
        };
        (*ret).line_number = (*info).line_number;
        (*ret).column_number = (*info).column_number;
        (*ret).breakpoint_type = type_;
        to_string16(&raw mut (*ret).selector, &raw const (*info).selector);
        to_string16(&raw mut (*ret).condition, &raw const (*info).condition);
    }
}

impl V8DebuggerAgentImpl {
    pub unsafe fn construct(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        frontend_channel: *mut FrontendChannel,
        state: *mut DictionaryValue,
        embedder_breakpoints: *mut VectorV8URLBreakpoint,
    ) {
        *(this as *mut Backend) = Backend::new();
        (*this).base.vptr = &raw const V8_DEBUGGER_AGENT_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_inspector = V8InspectorSessionImpl::inspector(session);
        (*this).m_debugger = V8InspectorImpl::debugger((*this).m_inspector);
        (*this).m_session = session;
        (*this).m_enable_state = EnableState::Disabled;
        (*this).m_state = state;
        (*this).m_frontend = Frontend::new(frontend_channel);
        (*this).m_isolate = V8InspectorImpl::isolate((*this).m_inspector);
        (*this).m_scripts = UnorderedMapV8DebuggerScript::new();
        (*this).m_breakpoint_id_to_debugger_breakpoint_ids = UnorderedMapI32VectorString16::new();
        (*this).m_debugger_breakpoint_id_to_breakpoint_id = UnorderedMapString16::new();
        MapDisassemblyCollectorImpl::construct(&raw mut (*this).m_wasm_disassemblies);
        (*this).m_next_wasm_disassembly_stream_id = 0;
        (*this).m_max_script_cache_size = 0;
        (*this).m_cached_script_size = 0;
        (*this).m_cached_scripts = deque::<CachedScript>::new();
        (*this).m_break_reason = VectorString16PairAllocator::new();
        (*this).m_skip_all_pauses = false;
        (*this).m_skip_all_pauses_from_embedder = false;
        (*this).m_breakpoints_active = false;
        (*this).m_instrumentation_finished = true;
        (*this).m_skip_anonymous_scripts = false;
        (*this).m_blackbox_pattern = UniquePtrV8Regex::new();
        (*this).m_blackboxed_positions = UnorderedMapI32PairVector::new();
        (*this).m_skip_list = UnorderedMapI32PairVector::new();
        (*this).m_enter_ranges = UnorderedMapI32PairVector::new();
        (*this).m_blackboxed_execution_contexts = UnorderedSetString16::new();
        MapBreakpointInfo::construct(&raw mut (*this).m_url_breakpoints);
        for bp in rt::each(
            VectorV8URLBreakpoint::begin(embedder_breakpoints).__i,
            VectorV8URLBreakpoint::end(embedder_breakpoints).__i,
        ) {
            rt::object!(String16, id = to_string16(&raw const (*bp).breakpoint_id));
            rt::object!(info = BreakpointInfo::from_url_breakpoint(bp));
            BreakpointInfo::assign_move(
                MapBreakpointInfo::index_string16(&raw mut (*this).m_url_breakpoints, id),
                info,
            );
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const V8_DEBUGGER_AGENT_IMPL_VTABLE.0.0.slots as *const rt::Table;
        MapBreakpointInfo::destroy_3(&raw mut (*this).m_url_breakpoints);
        UnorderedSetString16::destroy_3(&raw mut (*this).m_blackboxed_execution_contexts);
        UnorderedMapI32PairVector::destroy_7(&raw mut (*this).m_enter_ranges);
        UnorderedMapI32PairVector::destroy_7(&raw mut (*this).m_skip_list);
        UnorderedMapI32PairVector::destroy_7(&raw mut (*this).m_blackboxed_positions);
        UniquePtrV8Regex::destroy_2::<()>(&raw mut (*this).m_blackbox_pattern);
        VectorString16PairAllocator::destroy_5(&raw mut (*this).m_break_reason);
        deque::<CachedScript>::destroy_2::<5, 5>(&raw mut (*this).m_cached_scripts);
        MapDisassemblyCollectorImpl::destroy_11(&raw mut (*this).m_wasm_disassemblies);
        UnorderedMapString16::destroy_2(&raw mut (*this).m_debugger_breakpoint_id_to_breakpoint_id);
        UnorderedMapI32VectorString16::destroy_7(&raw mut (*this).m_breakpoint_id_to_debugger_breakpoint_ids);
        UnorderedMapV8DebuggerScript::destroy_7(&raw mut (*this).m_scripts);
        Backend::destroy(this as *mut Backend);
    }

    pub unsafe fn enable_impl(this: *mut Self) {
        (*this).m_enable_state = EnableState::Enabled;
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), DEBUGGER_ENABLED.p() as *const i8);
                    t.live()
                },
                true,
            );
        }
        V8Debugger::enable((*this).m_debugger);
        rt::object!(
            VectorV8DebuggerScriptUniquePtrAllocator,
            compiled_scripts = V8Debugger::get_compiled_scripts(
                (*this).m_debugger,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
                this
            )
        );
        for script in rt::each(
            VectorV8DebuggerScriptUniquePtrAllocator::begin(compiled_scripts).__i,
            VectorV8DebuggerScriptUniquePtrAllocator::end(compiled_scripts).__i,
        ) {
            Self::did_parse_source(this, UniquePtrV8DebuggerScript::new_move(script));
        }
        {
            rt::temp!(t, String16);
            (*this).m_breakpoints_active = DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), BREAKPOINTS_ACTIVE_WHEN_ENABLED.p() as *const i8);
                    t.live()
                },
                true,
            );
        }
        if (*this).m_breakpoints_active {
            V8Debugger::set_breakpoints_active((*this).m_debugger, true);
        }
        if Self::is_paused(this) {
            Self::did_pause(
                this,
                0,
                Local::<Value>::new(),
                &rt::scoped(VectorI32Allocator::new()).0,
                ExceptionType::Exception,
                false,
                EnumSet::<BreakReason, i32> { bits: 1, _of: std::marker::PhantomData },
            );
        }
    }

    /// Part of the protocol.
    pub unsafe fn enable(
        ret: *mut DispatchResponse,
        this: *mut Self,
        max_scripts_cache_size: optional<f64>,
        out_debugger_id: *mut String16,
    ) {
        if matches!((*this).m_enable_state, EnableState::Stopping) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Debugger is stopping".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        (*this).m_max_script_cache_size =
            saturated_cast::<
                f64,
                usize,
                { SATURATE_FAST_OP_IS_SUPPORTED },
                SaturateFastOpF64<usize>,
                DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
            >(optional::<f64>::value_or(&raw const max_scripts_cache_size, &mut f64::MAX));
        {
            rt::temp!(t, String16);
            DictionaryValue::set_double(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), MAX_SCRIPT_CACHE_SIZE.p() as *const i8);
                    t.live()
                },
                (*this).m_max_script_cache_size as f64,
            );
        }
        {
            let mut t = rt::room!(V8DebuggerId);
            rt::temp!(t_2, String16);
            V8DebuggerId::to_string(t_2.p(), {
                t = V8Debugger::debugger_id_for(
                    (*this).m_debugger,
                    V8InspectorSessionImpl::context_group_id((*this).m_session),
                );
                &raw const t
            });
            String16::assign_move(out_debugger_id, t_2.live());
        }
        if Self::enabled(this) {
            DispatchResponse::success(ret);
            return;
        }
        let object = V8InspectorImpl::client((*this).m_inspector);
        if !((**(object as *const *const V8InspectorClientVtable)).can_execute_scripts)(
            object,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Script execution is prohibited".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        Self::enable_impl(this);
        DispatchResponse::success(ret);
    }

    pub unsafe fn disable(ret: *mut DispatchResponse, this: *mut Self) {
        if !Self::enabled(this) {
            DispatchResponse::success(ret);
            return;
        }
        MapBreakpointInfo::clear(&raw mut (*this).m_url_breakpoints);
        {
            rt::temp!(t, String16);
            DictionaryValue::remove((*this).m_state, {
                String16::construct_from_str(t.p(), BREAKPOINT_HINTS.p() as *const i8);
                t.live()
            });
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::remove((*this).m_state, {
                String16::construct_from_str(t.p(), INSTRUMENTATION_BREAKPOINTS.p() as *const i8);
                t.live()
            });
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_integer(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), PAUSE_ON_EXCEPTIONS_STATE.p() as *const i8);
                    t.live()
                },
                ExceptionBreakState::NoBreakOnException as i32,
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_integer(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), ASYNC_CALL_STACK_DEPTH.p() as *const i8);
                    t.live()
                },
                0,
            );
        }
        if (*this).m_breakpoints_active {
            V8Debugger::set_breakpoints_active((*this).m_debugger, false);
            (*this).m_breakpoints_active = false;
        }
        UnorderedMapI32PairVector::clear(&raw mut (*this).m_blackboxed_positions);
        UniquePtrV8Regex::reset::<()>(&raw mut (*this).m_blackbox_pattern, std::ptr::null_mut::<V8Regex>());
        Self::reset_blackboxed_state_cache(this);
        UnorderedMapI32PairVector::clear(&raw mut (*this).m_skip_list);
        UnorderedMapI32PairVector::clear(&raw mut (*this).m_enter_ranges);
        UnorderedMapV8DebuggerScript::clear(&raw mut (*this).m_scripts);
        deque::<CachedScript>::clear::<5, 5>(&raw mut (*this).m_cached_scripts);
        (*this).m_cached_script_size = 0;
        (*this).m_max_script_cache_size = 0;
        {
            rt::temp!(t, String16);
            DictionaryValue::set_double(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), MAX_SCRIPT_CACHE_SIZE.p() as *const i8);
                    t.live()
                },
                0.0,
            );
        }
        let mut begin = UnorderedMapString16::begin(&raw mut (*this).m_debugger_breakpoint_id_to_breakpoint_id);
        let end = UnorderedMapString16::end(&raw mut (*this).m_debugger_breakpoint_id_to_breakpoint_id);
        while !eq::<i32, String16>(begin, end) {
            let it = begin.deref() as *const pair<i32, String16>;
            V8Debugger::remove_breakpoint((*this).m_debugger, (*it).first);
            __hash_map_iterator::<__hash_iterator<*mut HashNodeString16>>::inc(&raw mut begin);
        }
        UnorderedMapI32VectorString16::clear(&raw mut (*this).m_breakpoint_id_to_debugger_breakpoint_ids);
        UnorderedMapString16::clear(&raw mut (*this).m_debugger_breakpoint_id_to_breakpoint_id);
        MapDisassemblyCollectorImpl::clear_4(&raw mut (*this).m_wasm_disassemblies);
        V8Debugger::set_async_call_stack_depth((*this).m_debugger, this, 0);
        Self::clear_break_details(this);
        (*this).m_skip_all_pauses = false;
        (*this).m_skip_all_pauses_from_embedder = false;
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), SKIP_ALL_PAUSES.p() as *const i8);
                    t.live()
                },
                false,
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::remove((*this).m_state, {
                String16::construct_from_str(t.p(), BLACKBOX_PATTERN.p() as *const i8);
                t.live()
            });
        }
        (*this).m_enable_state = EnableState::Disabled;
        (*this).m_instrumentation_finished = true;
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), DEBUGGER_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            );
        }
        V8Debugger::disable((*this).m_debugger);
        DispatchResponse::success(ret);
    }

    pub unsafe fn restore(this: *mut Self) {
        if {
            rt::temp!(t, String16);
            !DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), DEBUGGER_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            )
        } {
            return;
        }
        let object = V8InspectorImpl::client((*this).m_inspector);
        if !((**(object as *const *const V8InspectorClientVtable)).can_execute_scripts)(
            object,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        ) {
            return;
        }
        Self::enable_impl(this);
        let mut max_script_cache_size: f64 = 0.0;
        {
            rt::temp!(t, String16);
            DictionaryValue::get_double(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), MAX_SCRIPT_CACHE_SIZE.p() as *const i8);
                    t.live()
                },
                &raw mut max_script_cache_size,
            );
        }
        (*this).m_max_script_cache_size = saturated_cast::<
            f64,
            usize,
            { SATURATE_FAST_OP_IS_SUPPORTED },
            SaturateFastOpF64<usize>,
            DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
        >(max_script_cache_size);
        let mut pause_state = ExceptionBreakState::NoBreakOnException as i32;
        {
            rt::temp!(t, String16);
            DictionaryValue::get_integer(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), PAUSE_ON_EXCEPTIONS_STATE.p() as *const i8);
                    t.live()
                },
                &raw mut pause_state,
            );
        }
        Self::set_pause_on_exceptions_impl(this, pause_state);
        Self::update_skip_all_pauses(this);
        let mut async_call_stack_depth: i32 = 0;
        {
            rt::temp!(t, String16);
            DictionaryValue::get_integer(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), ASYNC_CALL_STACK_DEPTH.p() as *const i8);
                    t.live()
                },
                &raw mut async_call_stack_depth,
            );
        }
        V8Debugger::set_async_call_stack_depth((*this).m_debugger, this, async_call_stack_depth);
        rt::object!(blackbox_pattern = String16::construct());
        if {
            rt::temp!(t, String16);
            DictionaryValue::get_string(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), BLACKBOX_PATTERN.p() as *const i8);
                    t.live()
                },
                blackbox_pattern,
            )
        } {
            {
                rt::temp!(t, DispatchResponse);
                Self::set_blackbox_pattern(t.p(), this, blackbox_pattern);
                t.live();
            }
        }
        {
            rt::temp!(t, String16);
            (*this).m_skip_anonymous_scripts = DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), SKIP_ANONYMOUS_SCRIPTS.p() as *const i8);
                    t.live()
                },
                false,
            );
        }
    }

    pub unsafe fn set_breakpoints_active(ret: *mut DispatchResponse, this: *mut Self, active: bool) {
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), BREAKPOINTS_ACTIVE_WHEN_ENABLED.p() as *const i8);
                    t.live()
                },
                active,
            );
        }
        if !Self::enabled(this) {
            DispatchResponse::success(ret);
            return;
        }
        if (*this).m_breakpoints_active == active {
            DispatchResponse::success(ret);
            return;
        }
        (*this).m_breakpoints_active = active;
        V8Debugger::set_breakpoints_active((*this).m_debugger, active);
        if !active && !VectorString16PairAllocator::empty(&raw const (*this).m_break_reason) {
            Self::clear_break_details(this);
            V8Debugger::set_pause_on_next_call(
                (*this).m_debugger,
                false,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_skip_all_pauses(ret: *mut DispatchResponse, this: *mut Self, skip: bool) {
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), SKIP_ALL_PAUSES.p() as *const i8);
                    t.live()
                },
                skip,
            );
        }
        Self::update_skip_all_pauses(this);
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_skip_all_pauses_for_internal_use(this: *mut Self, skip: bool) {
        (*this).m_skip_all_pauses_from_embedder = skip;
        Self::update_skip_all_pauses(this);
    }

    pub unsafe fn update_skip_all_pauses(this: *mut Self) {
        {
            rt::temp!(t, String16);
            (*this).m_skip_all_pauses = (*this).m_skip_all_pauses_from_embedder
                || DictionaryValue::boolean_property(
                    (*this).m_state,
                    {
                        String16::construct_from_str(t.p(), SKIP_ALL_PAUSES.p() as *const i8);
                        t.live()
                    },
                    false,
                );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher {
    pub regex: UniquePtrV8Regex,
    pub type_: BreakpointType,
    pub selector: *const String16,
}

impl Matcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrV8Regex::destroy_2::<()>(&raw mut (*this).regex); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        inspector: *mut V8InspectorImpl,
        type_: BreakpointType,
        selector: *const String16,
    ) {
        (*this).regex = UniquePtrV8Regex::new();
        (*this).type_ = type_;
        (*this).selector = selector;
        if type_ == breakpoint_type::BY_URL_REGEX {
            UniquePtrV8Regex::assign_move_unique_ptr_move(
                &raw mut (*this).regex,
                &mut rt::scoped(make_unique_v8_regex(inspector, selector, true, false)).0,
            );
        }
    }

    #[inline]
    pub unsafe fn matches(this: *mut Self, script: *const V8DebuggerScript) -> bool {
        match (*this).type_ {
            breakpoint_type::BY_URL => String16::eq(V8DebuggerScript::source_url(script), (*this).selector),
            breakpoint_type::BY_SCRIPT_HASH => String16::eq(V8DebuggerScript::hash(script), (*this).selector),
            breakpoint_type::BY_URL_REGEX => {
                V8Regex::match_(
                    (*this).regex.arrow(),
                    V8DebuggerScript::source_url(script),
                    0,
                    std::ptr::null_mut::<i32>(),
                ) != -1
            }
            breakpoint_type::BY_SCRIPT_ID => String16::eq(V8DebuggerScript::script_id(script), (*this).selector),
            _ => false,
        }
    }
}

impl rt::Destroy for Matcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher) { Matcher::destroy(this) }
}

impl V8DebuggerAgentImpl {
    pub unsafe fn set_breakpoint_by_url(
        ret: *mut DispatchResponse,
        this: *mut Self,
        line_number: i32,
        optional_url: *mut optional_2<String16, OptionalMoveBaseString16>,
        optional_url_regex: *mut optional_2<String16, OptionalMoveBaseString16>,
        optional_script_hash: *mut optional_2<String16, OptionalMoveBaseString16>,
        mut optional_column_number: optional<i32>,
        optional_condition: *mut optional_2<String16, OptionalMoveBaseString16>,
        embedder_breakpoint_id: *const String16,
        out_breakpoint_id: *mut String16,
        locations: *mut UniquePtrLocationUniquePtrVector,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        UniquePtrLocationUniquePtrVector::assign_move_vector_unique_ptr_move(
            locations,
            &mut rt::scoped(make_unique::<VectorLocationUniquePtrAllocator>(VectorLocationUniquePtrAllocator::new())).0,
        );
        let specified: i32 =
            if OptionalStorageBaseString16::has_value_2(&raw const (*optional_url).base.base.base.base.base) {
                1
            } else {
                0
            } + if OptionalStorageBaseString16::has_value_2(&raw const (*optional_url_regex).base.base.base.base.base) {
                1
            } else {
                0
            } + if OptionalStorageBaseString16::has_value_2(&raw const (*optional_script_hash).base.base.base.base.base)
            {
                1
            } else {
                0
            };
        if specified != 1 {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Either url or urlRegex or scriptHash must be specified.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let mut column_number: i32 = 0;
        if optional_column_number.base.base.base.base.base.has_value() {
            column_number = *optional::<i32>::value_mut(&raw mut optional_column_number);
            if column_number < 0 {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Incorrect column number".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
        }
        let mut type_ = breakpoint_type::BY_URL;
        rt::object!(selector = String16::construct());
        if OptionalStorageBaseString16::has_value_2(&raw const (*optional_url_regex).base.base.base.base.base) {
            String16::assign(selector, optional_2::<String16, OptionalMoveBaseString16>::value_mut(optional_url_regex));
            type_ = breakpoint_type::BY_URL_REGEX;
        } else if OptionalStorageBaseString16::has_value_2(&raw const (*optional_url).base.base.base.base.base) {
            String16::assign(selector, optional_2::<String16, OptionalMoveBaseString16>::value_mut(optional_url));
            type_ = breakpoint_type::BY_URL;
        } else if OptionalStorageBaseString16::has_value_2(&raw const (*optional_script_hash).base.base.base.base.base)
        {
            String16::assign(
                selector,
                optional_2::<String16, OptionalMoveBaseString16>::value_mut(optional_script_hash),
            );
            type_ = breakpoint_type::BY_SCRIPT_HASH;
        }
        rt::object!(breakpoint_info = BreakpointInfo::construct());
        (*breakpoint_info).breakpoint_type = type_;
        (*breakpoint_info).line_number = line_number;
        (*breakpoint_info).column_number = optional_column_number;
        String16::assign(&raw mut (*breakpoint_info).selector, selector);
        let mut condition = rt::room!(String16);
        {
            rt::temp!(t, String16);
            String16::construct(t.p());
            optional_2::<String16, OptionalMoveBaseString16>::value_or::<*mut String16>(
                &raw mut condition,
                optional_condition,
                t.live(),
            );
        }
        let _condition = rt::guard(&raw mut condition);
        String16::assign(&raw mut (*breakpoint_info).condition, &raw const condition);
        let mut breakpoint_id = rt::room!(String16);
        if String16::is_empty(embedder_breakpoint_id) {
            generate_breakpoint_id_string16(&raw mut breakpoint_id, type_, selector, line_number, column_number);
        } else {
            String16::construct_copy(&raw mut breakpoint_id, embedder_breakpoint_id);
        }
        let _breakpoint_id = rt::guard(&raw mut breakpoint_id);
        if ne::<String16, BreakpointInfo, TreeNodeBreakpointInfo>(
            MapBreakpointInfo::find_3(&raw mut (*this).m_url_breakpoints, &raw const breakpoint_id),
            MapBreakpointInfo::end(&raw mut (*this).m_url_breakpoints),
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Breakpoint at specified location already exists.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::object!(matcher = Matcher::construct((*this).m_inspector, type_, selector));
        rt::scoped!(VectorString16Allocator, all_script_ids = VectorString16Allocator::new());
        VectorString16Allocator::reserve_2(
            &raw mut all_script_ids,
            UnorderedMapV8DebuggerScript::size(&raw const (*this).m_scripts),
        );
        let mut begin = UnorderedMapV8DebuggerScript::begin(&raw mut (*this).m_scripts);
        let end = UnorderedMapV8DebuggerScript::end(&raw mut (*this).m_scripts);
        while !eq::<String16, shared_ptr<V8DebuggerScript>>(begin, end) {
            let script_iter = begin.deref() as *const PairString16Const;
            VectorString16Allocator::push_back_2(&raw mut all_script_ids, &raw const (*script_iter).first);
            __hash_map_iterator::<HashIteratorString16HashValueTypeHashNodePtr>::inc(&raw mut begin);
        }
        rt::scoped!(UniquePtrDictionaryValue, hint = UniquePtrDictionaryValue::new());
        for script_id in rt::each(
            VectorString16Allocator::begin(&raw mut all_script_ids).__i,
            VectorString16Allocator::end(&raw mut all_script_ids).__i,
        ) {
            rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
            {
                rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
                if !Self::get_script_by_id(this, script_id, no_gc).is_null() {
                    <shared_ptr<V8DebuggerScript>>::assign(
                        &raw mut script,
                        *UnorderedMapV8DebuggerScript::at(&raw mut (*this).m_scripts, script_id),
                    );
                }
            }
            if !script.to_bool() {
                continue;
            }
            let is_match = Matcher::matches(matcher, script.deref());
            if !is_match {
                // Check Match First
                continue;
            }
            if !Self::enabled(this) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Debugger domain disabled during setBreakpoint".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            let mut adjusted_line_number = line_number;
            let mut adjusted_column_number = column_number;
            if hint.to_bool() {
                adjust_breakpoint_location(
                    script.deref(),
                    hint.get(),
                    &raw mut adjusted_line_number,
                    &raw mut adjusted_column_number,
                );
            }
            rt::scoped!(
                UniquePtrLocation,
                location = Self::set_breakpoint_impl_string16(
                    this,
                    &raw const breakpoint_id,
                    script_id,
                    &raw const condition,
                    adjusted_line_number,
                    adjusted_column_number
                )
            );
            if !Self::enabled(this) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Debugger domain disabled during setBreakpoint".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            // We need to look up the script again because setBreakpointImpl might have
            // triggered GC
            if location.to_bool() && type_ != breakpoint_type::BY_URL_REGEX {
                let is_active: bool = {
                    rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
                    !Self::get_script_by_id(this, script_id, no_gc).is_null()
                };
                if is_active {
                    UniquePtrDictionaryValue::assign_move::<(), ()>(
                        &raw mut hint,
                        &mut rt::scoped(breakpoint_hint(
                            script.deref(),
                            line_number,
                            column_number,
                            Debugger::Location::get_line_number(location.arrow()),
                            Debugger::Location::get_column_number(location.arrow(), adjusted_column_number),
                        ))
                        .0,
                    );
                }
            }
            if location.to_bool() {
                VectorLocationUniquePtrAllocator::emplace_back_13::<*mut UniquePtrLocation>(
                    (*locations).arrow(),
                    &raw mut location,
                );
            }
        }
        if hint.to_bool() {
            let breakpoint_hints: *mut DictionaryValue = {
                rt::temp!(t, String16);
                get_or_create_object((*this).m_state, {
                    String16::construct_from_str(t.p(), BREAKPOINT_HINTS.p() as *const i8);
                    t.live()
                })
            };
            DictionaryValue::set_object(
                breakpoint_hints,
                &raw const breakpoint_id,
                UniquePtrDictionaryValue::new_move(&raw mut hint),
            );
        }
        BreakpointInfo::assign_move(
            MapBreakpointInfo::index_string16(&raw mut (*this).m_url_breakpoints, &raw const breakpoint_id),
            breakpoint_info,
        );
        String16::assign(out_breakpoint_id, &raw const breakpoint_id);
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_breakpoint(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut location: UniquePtrLocation,
        optional_condition: *mut optional_2<String16, OptionalMoveBaseString16>,
        out_breakpoint_id: *mut String16,
        actual_location: *mut UniquePtrLocation,
    ) {
        let _location = rt::guard(&raw mut location);
        rt::local!(breakpoint_id, String16);
        {
            rt::temp!(t, String16);
            Debugger::Location::get_script_id(t.p(), location.arrow());
            generate_breakpoint_id_string16(
                breakpoint_id,
                breakpoint_type::BY_SCRIPT_ID,
                t.live(),
                Debugger::Location::get_line_number(location.arrow()),
                Debugger::Location::get_column_number(location.arrow(), 0),
            );
        }
        let _breakpoint_id = rt::guard(breakpoint_id);
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        if !eq::<String16, VectorI32Allocator>(
            UnorderedMapI32VectorString16::find(
                &raw mut (*this).m_breakpoint_id_to_debugger_breakpoint_ids,
                breakpoint_id,
            ),
            UnorderedMapI32VectorString16::end(&raw mut (*this).m_breakpoint_id_to_debugger_breakpoint_ids),
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Breakpoint at specified location already exists.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, UniquePtrLocation);
            Debugger::Location::get_script_id(t.p(), location.arrow());
            *t_4.p() = Self::set_breakpoint_impl_string16(
                this,
                breakpoint_id,
                t.live(),
                {
                    optional_2::<String16, OptionalMoveBaseString16>::value_or::<*mut String16>(
                        t_3.p(),
                        optional_condition,
                        {
                            String16::construct(t_2.p());
                            t_2.live()
                        },
                    );
                    t_3.live()
                },
                Debugger::Location::get_line_number(location.arrow()),
                Debugger::Location::get_column_number(location.arrow(), 0),
            );
            UniquePtrLocation::assign_move::<(), ()>(actual_location, t_4.live());
        }
        if !(*actual_location).to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Could not resolve breakpoint".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        String16::assign(out_breakpoint_id, breakpoint_id);
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_breakpoint_on_function_call(
        ret: *mut DispatchResponse,
        this: *mut Self,
        function_object_id: *const String16,
        optional_condition: *mut optional_2<String16, OptionalMoveBaseString16>,
        out_breakpoint_id: *mut String16,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::object!(scope = ObjectScope::construct((*this).m_session, function_object_id));
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        if !Value::is_function(Local::<Value>::arrow(&ObjectScope::object(scope))) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Could not find function with given id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let function = Local::<Function>::cast(ObjectScope::object(scope));
        rt::object!(String16, breakpoint_id = generate_breakpoint_id(breakpoint_type::BREAKPOINT_AT_ENTRY, function));
        if !eq::<String16, VectorI32Allocator>(
            UnorderedMapI32VectorString16::find(
                &raw mut (*this).m_breakpoint_id_to_debugger_breakpoint_ids,
                breakpoint_id,
            ),
            UnorderedMapI32VectorString16::end(&raw mut (*this).m_breakpoint_id_to_debugger_breakpoint_ids),
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Breakpoint at specified location already exists.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let condition: Local<String> = {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            to_v8_string((*this).m_isolate, {
                optional_2::<String16, OptionalMoveBaseString16>::value_or::<*mut String16>(
                    t_2.p(),
                    optional_condition,
                    {
                        String16::construct(t.p());
                        t.live()
                    },
                );
                t_2.live()
            })
        };
        Self::set_breakpoint_impl(this, breakpoint_id, function, condition);
        String16::assign(out_breakpoint_id, breakpoint_id);
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_instrumentation_breakpoint(
        ret: *mut DispatchResponse,
        this: *mut Self,
        instrumentation: *const String16,
        out_breakpoint_id: *mut String16,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::object!(String16, breakpoint_id = generate_instrumentation_breakpoint_id(instrumentation));
        let breakpoints: *mut DictionaryValue = {
            rt::temp!(t, String16);
            get_or_create_object((*this).m_state, {
                String16::construct_from_str(t.p(), INSTRUMENTATION_BREAKPOINTS.p() as *const i8);
                t.live()
            })
        };
        if !DictionaryValue::get(breakpoints, breakpoint_id).is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Instrumentation breakpoint is already enabled.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        DictionaryValue::set_boolean(breakpoints, breakpoint_id, true);
        String16::assign(out_breakpoint_id, breakpoint_id);
        DispatchResponse::success(ret);
    }

    pub unsafe fn remove_breakpoint(ret: *mut DispatchResponse, this: *mut Self, breakpoint_id: *const String16) {
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let mut type_: BreakpointType = 0;
        rt::object!(selector = String16::construct());
        let url_breakpoint = MapBreakpointInfo::find_3(&raw mut (*this).m_url_breakpoints, breakpoint_id);
        if ne::<String16, BreakpointInfo, TreeNodeBreakpointInfo>(
            url_breakpoint,
            MapBreakpointInfo::end(&raw mut (*this).m_url_breakpoints),
        ) {
            type_ = (*__map_iterator::<TreeIteratorBreakpointInfo>::arrow(&raw const url_breakpoint))
                .second
                .breakpoint_type;
            String16::assign(
                selector,
                &raw const (*__map_iterator::<TreeIteratorBreakpointInfo>::arrow(&raw const url_breakpoint))
                    .second
                    .selector,
            );
            MapBreakpointInfo::erase_tree_iterator_value_type___tree_iterator___map_iterator_3(
                &raw mut (*this).m_url_breakpoints,
                url_breakpoint,
            );
        } else {
            if !parse_breakpoint_id(
                breakpoint_id,
                &raw mut type_,
                selector,
                std::ptr::null_mut::<i32>(),
                std::ptr::null_mut::<i32>(),
            ) {
                DispatchResponse::success(ret);
                return;
            }
            if type_ == breakpoint_type::INSTRUMENTATION_BREAKPOINT {
                let breakpoints: *mut DictionaryValue = {
                    rt::temp!(t, String16);
                    DictionaryValue::get_object((*this).m_state, {
                        String16::construct_from_str(t.p(), INSTRUMENTATION_BREAKPOINTS.p() as *const i8);
                        t.live()
                    })
                };
                if !breakpoints.is_null() {
                    DictionaryValue::remove(breakpoints, breakpoint_id);
                }
            }
        }
        rt::object!(matcher = Matcher::construct((*this).m_inspector, type_, selector));
        let breakpoint_hints: *mut DictionaryValue = {
            rt::temp!(t, String16);
            DictionaryValue::get_object((*this).m_state, {
                String16::construct_from_str(t.p(), BREAKPOINT_HINTS.p() as *const i8);
                t.live()
            })
        };
        if !breakpoint_hints.is_null() {
            DictionaryValue::remove(breakpoint_hints, breakpoint_id);
        }
        // Get a list of scripts to remove breakpoints.
        // TODO(duongn): we can do better here if from breakpoint id we can tell it is
        // not Wasm breakpoint.
        rt::scoped!(VectorString16Allocator, all_script_ids = VectorString16Allocator::new());
        VectorString16Allocator::reserve_2(
            &raw mut all_script_ids,
            UnorderedMapV8DebuggerScript::size(&raw const (*this).m_scripts),
        );
        let mut begin = UnorderedMapV8DebuggerScript::begin(&raw mut (*this).m_scripts);
        let end = UnorderedMapV8DebuggerScript::end(&raw mut (*this).m_scripts);
        while !eq::<String16, shared_ptr<V8DebuggerScript>>(begin, end) {
            let script_iter = begin.deref() as *const PairString16Const;
            VectorString16Allocator::push_back_2(&raw mut all_script_ids, &raw const (*script_iter).first);
            __hash_map_iterator::<HashIteratorString16HashValueTypeHashNodePtr>::inc(&raw mut begin);
        }
        let is_instrumentation = type_ == breakpoint_type::INSTRUMENTATION_BREAKPOINT;
        rt::scoped!(
            VectorV8DebuggerScriptSharedPtrAllocator,
            scripts = VectorV8DebuggerScriptSharedPtrAllocator::new()
        );
        for script_id in rt::each(
            VectorString16Allocator::begin(&raw mut all_script_ids).__i,
            VectorString16Allocator::end(&raw mut all_script_ids).__i,
        ) {
            rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
            {
                rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
                if !Self::get_script_by_id(this, script_id, no_gc).is_null() {
                    <shared_ptr<V8DebuggerScript>>::assign(
                        &raw mut script,
                        *UnorderedMapV8DebuggerScript::at(&raw mut (*this).m_scripts, script_id),
                    );
                }
            }
            if !script.to_bool() {
                continue;
            }
            let is_match = Matcher::matches(matcher, script.deref());
            if !is_match && !is_instrumentation {
                // Check Match First
                continue;
            }
            if !Self::enabled(this) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Debugger domain disabled during removeBreakpoint".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            if matches!(V8DebuggerScript::get_language(script.arrow()), V8DebuggerScriptLanguage::WebAssembly) {
                VectorV8DebuggerScriptSharedPtrAllocator::push_back_7(&raw mut scripts, &raw const script);
            }
        }
        Self::remove_breakpoint_impl(this, breakpoint_id, &raw const scripts);
        DispatchResponse::success(ret);
    }

    pub unsafe fn remove_breakpoint_impl(
        this: *mut Self,
        breakpoint_id: *const String16,
        scripts: *const VectorV8DebuggerScriptSharedPtrAllocator,
    ) {
        let debugger_breakpoint_ids_iterator = UnorderedMapI32VectorString16::find(
            &raw mut (*this).m_breakpoint_id_to_debugger_breakpoint_ids,
            breakpoint_id,
        );
        if eq::<String16, VectorI32Allocator>(
            debugger_breakpoint_ids_iterator,
            UnorderedMapI32VectorString16::end(&raw mut (*this).m_breakpoint_id_to_debugger_breakpoint_ids),
        ) {
            return;
        }
        let range = &raw mut (*debugger_breakpoint_ids_iterator.arrow()).second;
        for id in rt::each(VectorI32Allocator::begin(range).__i, VectorI32Allocator::end(range).__i) {
            for script in rt::each(
                VectorV8DebuggerScriptSharedPtrAllocator::begin_const(scripts).__i,
                VectorV8DebuggerScriptSharedPtrAllocator::end_const(scripts).__i,
            ) {
                V8DebuggerScript::remove_wasm_breakpoint((*script).arrow(), *id);
            }
            V8Debugger::remove_breakpoint((*this).m_debugger, *id);
            UnorderedMapString16::erase_k(&raw mut (*this).m_debugger_breakpoint_id_to_breakpoint_id, id);
        }
        UnorderedMapI32VectorString16::erase_k(
            &raw mut (*this).m_breakpoint_id_to_debugger_breakpoint_ids,
            breakpoint_id,
        );
    }

    pub unsafe fn get_possible_breakpoints(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut start: UniquePtrLocation,
        mut end: UniquePtrLocation,
        restrict_to_function: optional<bool>,
        locations: *mut UniquePtrBreakLocationUniquePtrVector,
    ) {
        let _start = rt::guard(&raw mut start);
        let _end = rt::guard(&raw mut end);
        let mut script_id = rt::room!(String16);
        Debugger::Location::get_script_id(&raw mut script_id, start.arrow());
        let _script_id = rt::guard(&raw mut script_id);
        if Debugger::Location::get_line_number(start.arrow()) < 0
            || Debugger::Location::get_column_number(start.arrow(), 0) < 0
        {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"start.lineNumber and start.columnNumber should be >= 0".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::local!(
            v8_start = Location::construct_with_line_number(
                Debugger::Location::get_line_number(start.arrow()),
                Debugger::Location::get_column_number(start.arrow(), 0)
            )
        );
        rt::local!(v8_end = Location::construct());
        if end.to_bool() {
            if {
                rt::temp!(t, String16);
                Debugger::Location::get_script_id(t.p(), end.arrow());
                String16::ne(t.live(), &raw const script_id)
            } {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Locations should contain the same scriptId".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            let line = Debugger::Location::get_line_number(end.arrow());
            let column = Debugger::Location::get_column_number(end.arrow(), 0);
            if line < 0 || column < 0 {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"end.lineNumber and end.columnNumber should be >= 0".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            {
                rt::local!(t = Location::construct_with_line_number(line, column));
                *v8_end = *t;
            }
        }
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !Self::get_script_by_id(this, &raw const script_id, no_gc).is_null() {
                <shared_ptr<V8DebuggerScript>>::assign(
                    &raw mut script,
                    *UnorderedMapV8DebuggerScript::at(&raw mut (*this).m_scripts, &raw const script_id),
                );
            }
        }
        if !script.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Script not found".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::scoped!(VectorBreakLocationAllocator, v8_locations = VectorBreakLocationAllocator::new());
        {
            let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
            let context_id = V8DebuggerScript::execution_context_id(script.arrow());
            rt::scoped!(
                shared_ptr<InspectedContext>,
                inspected = V8InspectorImpl::get_context((*this).m_inspector, context_id)
            );
            if !inspected.to_bool() {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Cannot retrive script context".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            rt::object!(context_scope = ContextScope::construct(InspectedContext::context(inspected.arrow())));
            rt::object!(
                microtasks = MicrotasksScope::construct(
                    InspectedContext::context(inspected.arrow()),
                    MicrotasksScopeType::DoNotRunMicrotasks
                )
            );
            rt::object!(try_catch = TryCatch::construct((*this).m_isolate));
            V8DebuggerScript::get_possible_breakpoints(
                script.arrow(),
                v8_start,
                v8_end,
                optional::<bool>::value_or(&raw const restrict_to_function, &mut false),
                &raw mut v8_locations,
            );
        }
        UniquePtrBreakLocationUniquePtrVector::assign_move_vector_unique_ptr_move(
            locations,
            &mut rt::scoped(make_unique::<VectorBreakLocationUniquePtrAllocator>(
                VectorBreakLocationUniquePtrAllocator::new(),
            ))
            .0,
        );
        // TODO(1106269): Return an error instead of capping the number of
        // breakpoints.
        let num_breakpoints_to_send =
            VectorBreakLocationAllocator::size(&raw const v8_locations).min(MAX_NUM_BREAKPOINTS);
        for i in 0..num_breakpoints_to_send {
            rt::scoped!(
                UniquePtrBreakLocation,
                break_location = BreakLocationBuilder::<6>::build(BreakLocationBuilder::<6>::set_column_number(
                    BreakLocationBuilder::<2>::set_line_number(
                        BreakLocationBuilder::<0>::set_script_id(
                            &mut rt::scoped(BreakLocation::create()).0,
                            &raw const script_id
                        ),
                        Location::get_line_number(
                            VectorBreakLocationAllocator::index(&raw mut v8_locations, i) as *const Location
                        )
                    ),
                    Location::get_column_number(
                        VectorBreakLocationAllocator::index(&raw mut v8_locations, i) as *const Location
                    )
                ))
            );
            if !matches!(
                (*VectorBreakLocationAllocator::index(&raw mut v8_locations, i)).type_(),
                BreakLocationType::CommonBreakLocation
            ) {
                {
                    rt::temp!(t, String16);
                    BreakLocation::set_type(break_location.arrow(), {
                        break_location_type(
                            t.p(),
                            (*VectorBreakLocationAllocator::index(&raw mut v8_locations, i)).type_(),
                        );
                        t.live()
                    });
                }
            }
            VectorBreakLocationUniquePtrAllocator::emplace_back_13::<*mut UniquePtrBreakLocation>(
                (*locations).arrow(),
                &raw mut break_location,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn continue_to_location(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut location: UniquePtrLocation,
        target_call_frames: *mut optional_2<String16, OptionalMoveBaseString16>,
    ) {
        let _location = rt::guard(&raw mut location);
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        if !Self::is_paused(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_PAUSED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if {
                rt::temp!(t, String16);
                Debugger::Location::get_script_id(t.p(), location.arrow());
                !Self::get_script_by_id(this, t.live(), no_gc).is_null()
            } {
                {
                    rt::temp!(t, String16);
                    Debugger::Location::get_script_id(t.p(), location.arrow());
                    <shared_ptr<V8DebuggerScript>>::assign(
                        &raw mut script,
                        *UnorderedMapV8DebuggerScript::at(&raw mut (*this).m_scripts, t.live()),
                    );
                }
            }
        }
        if !script.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Cannot continue to specified location".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let context_id = V8DebuggerScript::execution_context_id(script.arrow());
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected = V8InspectorImpl::get_context((*this).m_inspector, context_id)
        );
        if !inspected.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Cannot continue to specified location".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        UnorderedMapI32PairVector::clear(&raw mut (*this).m_skip_list);
        let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
        rt::object!(context_scope = ContextScope::construct(InspectedContext::context(inspected.arrow())));
        let was_instrumentation_finished = (*this).m_instrumentation_finished;
        (*this).m_instrumentation_finished = true;
        {
            rt::temp!(t, String16);
            V8Debugger::continue_to_location(
                ret,
                (*this).m_debugger,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
                script.get(),
                UniquePtrLocation::new_move(&raw mut location),
                {
                    optional_2::<String16, OptionalMoveBaseString16>::value_or_str(t.p(), target_call_frames, ANY.p());
                    t.live()
                },
            );
        }
        let _response = rt::guard(ret);
        if !DispatchResponse::is_success(ret) {
            (*this).m_instrumentation_finished = was_instrumentation_finished;
        }
        core::mem::forget(_response);
    }

    pub unsafe fn get_stack_trace(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut in_stack_trace_id: UniquePtrStackTraceId_2,
        out_stack_trace: *mut UniquePtrStackTrace_2,
    ) {
        let _in_stack_trace_id = rt::guard(&raw mut in_stack_trace_id);
        let mut is_ok = false;
        let id: isize = {
            rt::temp!(t, String16);
            StackTraceId::get_id(t.p(), in_stack_trace_id.arrow());
            String16::to_integer64(t.live(), &raw mut is_ok)
        };
        if !is_ok {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Invalid stack trace id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let debugger_id: V8DebuggerId = if StackTraceId::has_debugger_id(in_stack_trace_id.arrow()) {
            {
                let mut t = rt::room!(V8DebuggerId);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                StackTraceId::get_debugger_id(t_3.p(), in_stack_trace_id.arrow(), {
                    String16::construct(t_2.p());
                    t_2.live()
                });
                V8DebuggerId::construct_from_string16(&raw mut t, t_3.live());
                t
            }
        } else {
            V8Debugger::debugger_id_for((*this).m_debugger, V8InspectorSessionImpl::context_group_id((*this).m_session))
        };
        if !V8DebuggerId::is_valid(&raw const debugger_id) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Invalid stack trace id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::local!(
            v8_stack_trace_id =
                V8StackTraceId::construct_with_id(id as usize, V8DebuggerId::pair(&raw const debugger_id))
        );
        if V8StackTraceId::is_invalid(v8_stack_trace_id) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Invalid stack trace id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::scoped!(
            shared_ptr<AsyncStackTrace>,
            stack = V8Debugger::stack_trace_for(
                (*this).m_debugger,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
                v8_stack_trace_id
            )
        );
        if !stack.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Stack trace with given id is not found".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        UniquePtrStackTrace_2::assign_move::<(), ()>(
            out_stack_trace,
            &mut rt::scoped(AsyncStackTrace::build_inspector_object(
                stack.arrow(),
                (*this).m_debugger,
                V8Debugger::max_async_call_chain_depth((*this).m_debugger),
            ))
            .0,
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn is_function_blackboxed(
        this: *mut Self,
        script_id: *const String16,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !Self::get_script_by_id(this, script_id, no_gc).is_null() {
                <shared_ptr<V8DebuggerScript>>::assign(
                    &raw mut script,
                    *UnorderedMapV8DebuggerScript::at(&raw mut (*this).m_scripts, script_id),
                );
            }
        }
        if !script.to_bool() {
            // Unknown scripts are blackboxed.
            return true;
        }
        let script_source_url = V8DebuggerScript::source_url(script.arrow());
        if (*this).m_blackbox_pattern.to_bool()
            && !String16::is_empty(script_source_url)
            && V8Regex::match_((*this).m_blackbox_pattern.arrow(), script_source_url, 0, std::ptr::null_mut::<i32>())
                != -1
        {
            return true;
        }
        if (*this).m_skip_anonymous_scripts && String16::is_empty(script_source_url) {
            return true;
        }
        if !UnorderedSetString16::empty(&raw const (*this).m_blackboxed_execution_contexts) {
            let context_id = V8DebuggerScript::execution_context_id(script.arrow());
            rt::scoped!(
                shared_ptr<InspectedContext>,
                inspected = V8InspectorImpl::get_context((*this).m_inspector, context_id)
            );
            if {
                let mut t = rt::room!(V8DebuggerId);
                rt::temp!(t_2, String16);
                inspected.to_bool()
                    && UnorderedSetString16::count(&raw const (*this).m_blackboxed_execution_contexts, {
                        V8DebuggerId::to_string(t_2.p(), {
                            t = InspectedContext::unique_id(inspected.arrow());
                            &raw const t
                        });
                        t_2.live()
                    }) > 0
            } {
                return true;
            }
        }
        let it_blackboxed_positions =
            UnorderedMapI32PairVector::find(&raw mut (*this).m_blackboxed_positions, script_id);
        if eq::<String16, VectorI32PairAllocatorI32>(
            it_blackboxed_positions,
            UnorderedMapI32PairVector::end(&raw mut (*this).m_blackboxed_positions),
        ) {
            return false;
        }
        is_within_one_range(&raw const (*it_blackboxed_positions.arrow()).second, start, end)
    }

    pub unsafe fn should_be_skipped(this: *mut Self, script_id: *const String16, line: i32, column: i32) -> bool {
        if UnorderedMapI32PairVector::empty(&raw const (*this).m_skip_list) {
            return false;
        }
        let it = UnorderedMapI32PairVector::find(&raw mut (*this).m_skip_list, script_id);
        if eq::<String16, VectorI32PairAllocatorI32>(it, UnorderedMapI32PairVector::end(&raw mut (*this).m_skip_list)) {
            return false;
        }
        let ranges = &raw const (*it.arrow()).second;
        let location = make_pair::<i32, i32>(line, column);
        let it_lower_bound = lower_bound_with_comp_ptr___wrap_iter_2::<
            pair<i32, i32>,
            Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>,
        >(
            VectorI32PairAllocatorI32::begin_const(ranges),
            VectorI32PairAllocatorI32::end_const(ranges),
            &raw const location,
            Some(position_comparator_plain),
        );
        let mut should_skip = false;
        if !eq_wrap_iter_wrap_iter::<pair<i32, i32>>(it_lower_bound, VectorI32PairAllocatorI32::end_const(ranges)) {
            // Skip lists are defined as pairs of locations that specify the
            // start and the end of ranges to skip: [ranges[0], ranges[1], ..], where
            // locations in [ranges[0], ranges[1]) should be skipped, i.e.
            // [(lineStart, columnStart), (lineEnd, columnEnd)).
            let is_same_as_lower_bound = utility::eq(location, *it_lower_bound.deref());
            let is_uneven_index =
                sub_wrap_iter::<pair<i32, i32>>(it_lower_bound, VectorI32PairAllocatorI32::begin_const(ranges)) % 2
                    != 0;
            should_skip = is_same_as_lower_bound ^ is_uneven_index;
        }
        should_skip
    }

    pub unsafe fn should_enter_function(
        this: *mut Self,
        script_id: *const String16,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        let it = UnorderedMapI32PairVector::find(&raw mut (*this).m_enter_ranges, script_id);
        !eq::<String16, VectorI32PairAllocatorI32>(it, UnorderedMapI32PairVector::end(&raw mut (*this).m_enter_ranges))
            && is_within_one_range(&raw const (*it.arrow()).second, start, end)
    }

    pub unsafe fn accepts_pause(this: *const Self, is_oom_break: bool) -> bool {
        Self::enabled(this) && (is_oom_break || !(*this).m_skip_all_pauses)
    }

    pub unsafe fn set_breakpoint_impl_string16(
        this: *mut Self,
        breakpoint_id: *const String16,
        script_id: *const String16,
        condition: *const String16,
        line_number: i32,
        column_number: i32,
    ) -> UniquePtrLocation {
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !Self::get_script_by_id(this, script_id, no_gc).is_null() {
                <shared_ptr<V8DebuggerScript>>::assign(
                    &raw mut script,
                    *UnorderedMapV8DebuggerScript::at(&raw mut (*this).m_scripts, script_id),
                );
            }
        }
        if !script.to_bool() || V8DebuggerScript::had_compile_error(script.arrow()) {
            return UniquePtrLocation::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut debugger_breakpoint_id: i32 = 0;
        rt::local!(location = Location::construct_with_line_number(line_number, column_number));
        let context_id = V8DebuggerScript::execution_context_id(script.arrow());
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected = V8InspectorImpl::get_context((*this).m_inspector, context_id)
        );
        if !inspected.to_bool() {
            return UniquePtrLocation::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        {
            rt::object!(context_scope = ContextScope::construct(InspectedContext::context(inspected.arrow())));
            rt::object!(try_catch = TryCatch::construct((*this).m_isolate));
            if !V8DebuggerScript::set_breakpoint(script.arrow(), condition, location, &raw mut debugger_breakpoint_id) {
                return UniquePtrLocation::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
        }
        String16::assign(
            UnorderedMapString16::index(
                &raw mut (*this).m_debugger_breakpoint_id_to_breakpoint_id,
                &raw const debugger_breakpoint_id,
            ),
            breakpoint_id,
        );
        VectorI32Allocator::push_back(
            UnorderedMapI32VectorString16::index(
                &raw mut (*this).m_breakpoint_id_to_debugger_breakpoint_ids,
                breakpoint_id,
            ),
            debugger_breakpoint_id,
        );
        LocationBuilder::<6>::build(LocationBuilder::<6>::set_column_number(
            LocationBuilder::<2>::set_line_number(
                LocationBuilder::<0>::set_script_id(&mut rt::scoped(Debugger::Location::create()).0, script_id),
                Location::get_line_number(location),
            ),
            Location::get_column_number(location),
        ))
    }

    pub unsafe fn set_breakpoint_impl(
        this: *mut Self,
        breakpoint_id: *const String16,
        function: Local<Function>,
        condition: Local<String>,
    ) {
        let mut debugger_breakpoint_id: i32 = 0;
        if !set_function_breakpoint(function, condition, &raw mut debugger_breakpoint_id) {
            return;
        }
        String16::assign(
            UnorderedMapString16::index(
                &raw mut (*this).m_debugger_breakpoint_id_to_breakpoint_id,
                &raw const debugger_breakpoint_id,
            ),
            breakpoint_id,
        );
        VectorI32Allocator::push_back(
            UnorderedMapI32VectorString16::index(
                &raw mut (*this).m_breakpoint_id_to_debugger_breakpoint_ids,
                breakpoint_id,
            ),
            debugger_breakpoint_id,
        );
    }

    pub unsafe fn search_in_content(
        ret: *mut DispatchResponse,
        this: *mut Self,
        script_id: *const String16,
        query: *const String16,
        optional_case_sensitive: optional<bool>,
        optional_is_regex: optional<bool>,
        results: *mut UniquePtrSearchMatchUniquePtrVector,
    ) {
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !Self::get_script_by_id(this, script_id, no_gc).is_null() {
                <shared_ptr<V8DebuggerScript>>::assign(
                    &raw mut script,
                    *UnorderedMapV8DebuggerScript::at(&raw mut (*this).m_scripts, script_id),
                );
            }
        }
        if !script.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c"No script for id: ".as_ptr(), {
                    String16::utf8(t.p(), script_id);
                    t.live()
                });
                DispatchResponse::server_error(ret, t_2.live());
            }
            return;
        }
        {
            rt::temp!(t, String16);
            let mut t_2 = false;
            let mut t_4 = false;
            rt::temp!(t_3, VectorSearchMatch_2);
            rt::temp!(t_5, UniquePtrSearchMatchUniquePtrVector);
            search_in_text_by_lines_impl(
                t_3.p(),
                (*this).m_inspector,
                {
                    V8DebuggerScript::source(t.p(), script.arrow(), 0, (2147483647u32 * 2 + 1) as usize);
                    t.live()
                },
                query,
                optional::<bool>::value_or(&raw const optional_case_sensitive, &raw mut t_2),
                optional::<bool>::value_or(&raw const optional_is_regex, &raw mut t_4),
            );
            *t_5.p() = make_unique::<VectorSearchMatch_2>(VectorSearchMatch_2::new_move(t_3.live()));
            UniquePtrSearchMatchUniquePtrVector::assign_move_vector_unique_ptr_move(results, t_5.live());
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_script_source(
        ret: *mut DispatchResponse,
        this: *mut Self,
        script_id: *const String16,
        new_content: *const String16,
        dry_run: optional<bool>,
        allow_top_frame_editing: optional<bool>,
        new_call_frames: *mut UniquePtrCallFrameUniquePtrVector,
        stack_changed: *mut optional<bool>,
        async_stack_trace: *mut UniquePtrStackTrace_2,
        async_stack_trace_id: *mut UniquePtrStackTraceId_2,
        status: *mut String16,
        opt_out_compile_error: *mut UniquePtrExceptionDetails,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"setScriptSource functionality no longer available".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::server_error(ret, t.live());
        }
    }

    pub unsafe fn restart_frame(
        ret: *mut DispatchResponse,
        this: *mut Self,
        call_frame_id: *const String16,
        mode: *mut optional_2<String16, OptionalMoveBaseString16>,
        new_call_frames: *mut UniquePtrCallFrameUniquePtrVector,
        async_stack_trace: *mut UniquePtrStackTrace_2,
        async_stack_trace_id: *mut UniquePtrStackTraceId_2,
    ) {
        if !Self::is_paused(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_PAUSED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        if !OptionalStorageBaseString16::has_value_2(&raw const (*mode).base.base.base.base.base) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Restarting frame without 'mode' not supported".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        if {
            rt::temp!(t, String16);
            String16::ne(optional_2::<String16, OptionalMoveBaseString16>::value_mut(mode), {
                String16::construct_from_str(t.p(), *STEP_INTO.p());
                t.live()
            })
        } {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"'StepInto' is the only valid mode".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::invalid_params(ret, t.live());
            }
            return;
        }
        rt::object!(scope = CallFrameScope::construct((*this).m_session, call_frame_id));
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        let call_frame_ordinal = CallFrameScope::frame_ordinal(scope) as i32;
        if !V8Debugger::restart_frame(
            (*this).m_debugger,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
            call_frame_ordinal,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Restarting frame failed".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        UnorderedMapI32PairVector::clear(&raw mut (*this).m_skip_list);
        {
            rt::temp!(t, String16);
            V8InspectorSessionImpl::release_object_group_string16((*this).m_session, {
                String16::construct_from_str(t.p(), BACKTRACE_OBJECT_GROUP.p() as *const i8);
                t.live()
            });
        }
        (*this).m_instrumentation_finished = true;
        V8Debugger::continue_program(
            (*this).m_debugger,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
            false,
        );
        UniquePtrCallFrameUniquePtrVector::assign_move_vector_unique_ptr_move(
            new_call_frames,
            &mut rt::scoped(make_unique::<VectorCallFrame>(VectorCallFrame::new())).0,
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_script_source(
        ret: *mut DispatchResponse,
        this: *mut Self,
        script_id: *const String16,
        script_source: *mut String16,
        bytecode: *mut optional_2<Binary, OptionalMoveBaseBinary>,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !Self::get_script_by_id(this, script_id, no_gc).is_null() {
                <shared_ptr<V8DebuggerScript>>::assign(
                    &raw mut script,
                    *UnorderedMapV8DebuggerScript::at(&raw mut (*this).m_scripts, script_id),
                );
            }
        }
        if !script.to_bool() {
            let cached_script_it = find_if::<DequeIteratorCachedScript, GetScriptSourceClosure, 5>(
                deque::<CachedScript>::begin::<5>(&raw mut (*this).m_cached_scripts),
                deque::<CachedScript>::end::<5>(&raw mut (*this).m_cached_scripts),
                GetScriptSourceClosure { script_id },
            );
            if !crate::lib::deque::eq::<CachedScript>(
                cached_script_it,
                deque::<CachedScript>::end::<5>(&raw mut (*this).m_cached_scripts),
            ) {
                String16::assign(script_source, &raw const (*cached_script_it.arrow()).source);
                optional_2::<Binary, OptionalMoveBaseBinary>::assign_v_2::<*mut Binary>(
                    bytecode,
                    &mut rt::scoped(Binary::from_span(span::<u8, *const u8>::from_r_vector_ref(
                        &raw mut (*cached_script_it.arrow()).bytecode,
                    )))
                    .0,
                );
                DispatchResponse::success(ret);
                return;
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c"No script for id: ".as_ptr(), {
                    String16::utf8(t.p(), script_id);
                    t.live()
                });
                DispatchResponse::server_error(ret, t_2.live());
            }
            return;
        }
        {
            rt::temp!(t, String16);
            V8DebuggerScript::source(t.p(), script.arrow(), 0, (2147483647u32 * 2 + 1) as usize);
            String16::assign_move(script_source, t.live());
        }
        rt::scoped!(VectorWasmType, bytecode_bytes = VectorWasmType::new());
        if {
            rt::temp!(t, Maybe<VectorWasmType>);
            V8DebuggerScript::get_wasm_bytecode(t.p(), script.arrow(), WASM_BYTECODE_MAX_LENGTH);
            Maybe::<VectorWasmType>::move_to(t.live(), &raw mut bytecode_bytes)
        } {
            if VectorWasmType::empty(&raw const bytecode_bytes) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        WASM_BYTECODE_EXCEEDS_TRANSFER_LIMIT.p() as *const i8,
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            optional_2::<Binary, OptionalMoveBaseBinary>::assign_v_2::<*mut Binary>(
                bytecode,
                &mut rt::scoped(Binary::from_bytes(
                    &mut rt::scoped(VectorWasmType::new_move(&raw mut bytecode_bytes)).0,
                ))
                .0,
            );
        }
        DispatchResponse::success(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetScriptSourceClosure {
    pub script_id: *const String16,
}

impl GetScriptSourceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, cached_script: *const CachedScript) -> bool {
        String16::eq(&raw const (*cached_script).script_id, (*this).script_id)
    }
}

impl Call<CachedScript> for GetScriptSourceClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, cached_script: *const CachedScript) -> bool {
        GetScriptSourceClosure::call(this, cached_script)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblyChunk {
    pub lines: VectorString16Allocator,
    pub line_offsets: VectorI32Allocator,
}

impl DisassemblyChunk {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorI32Allocator::destroy(&raw mut (*this).line_offsets);
        VectorString16Allocator::destroy_2(&raw mut (*this).lines);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for DisassemblyChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DisassemblyChunk::destroy(this) }
}

impl DisassemblyChunk {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { lines: VectorString16Allocator::new(), line_offsets: VectorI32Allocator::new() }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            lines: VectorString16Allocator::new_move(&raw mut (*other).lines),
            line_offsets: VectorI32Allocator::new_move(&raw mut (*other).line_offsets),
        }
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, size: usize) {
        VectorString16Allocator::reserve_2(&raw mut (*this).lines, size);
        VectorI32Allocator::reserve(&raw mut (*this).line_offsets, size);
    }
}

impl rt::Destroy for DisassemblyChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisassemblyChunk) { DisassemblyChunk::destroy(this) }
}

impl New for DisassemblyChunk {
    #[inline(always)]
    unsafe fn new() -> Self { DisassemblyChunk::new() }
}

impl modules_fuzztest::New<*mut DisassemblyChunk, false, (), (), (), false> for DisassemblyChunk {
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { DisassemblyChunk::new_move(other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblyCollectorImpl {
    pub base: DisassemblyCollector,
    pub writing_chunk_index: usize,
    pub reading_chunk_index: usize,
    pub total_number_of_lines: usize,
    pub chunks: VectorDisassemblyChunk,
}

impl DisassemblyCollectorImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorDisassemblyChunk::destroy_2(&raw mut (*this).chunks); }
}

impl Destroy<(), (), (), 0, 0, 0> for DisassemblyCollectorImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DisassemblyCollectorImpl::destroy(this) }
}

impl DisassemblyCollectorImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: DisassemblyCollector::new(),
            writing_chunk_index: 0,
            reading_chunk_index: 0,
            total_number_of_lines: 0,
            chunks: VectorDisassemblyChunk::new(),
        };
        this.base.vptr = &raw const DISASSEMBLY_COLLECTOR_IMPL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reserve_line_count(this: *mut Self, count: usize) {
        if count == 0 {
            return;
        }
        let num_chunks = count.wrapping_add(Self::LINES_PER_CHUNK).wrapping_sub(1) / Self::LINES_PER_CHUNK;
        VectorDisassemblyChunk::resize_usize_2(&raw mut (*this).chunks, num_chunks);
        for i in 0..num_chunks.wrapping_sub(1) {
            DisassemblyChunk::reserve(VectorDisassemblyChunk::index(&raw mut (*this).chunks, i), Self::LINES_PER_CHUNK);
        }
        let last = num_chunks.wrapping_sub(1);
        let mut last_size = count % Self::LINES_PER_CHUNK;
        if last_size == 0 {
            last_size = Self::LINES_PER_CHUNK;
        }
        DisassemblyChunk::reserve(VectorDisassemblyChunk::index(&raw mut (*this).chunks, last), last_size);
    }

    #[inline]
    pub unsafe fn add_line(this: *mut Self, mut src: *const i8, mut length: usize, bytecode_offset: u32) {
        VectorString16Allocator::emplace_back_23::<*const i8, usize, *const i8, *mut usize>(
            &raw mut (*VectorDisassemblyChunk::index(&raw mut (*this).chunks, (*this).writing_chunk_index)).lines,
            &raw mut src,
            &raw mut length,
        );
        VectorI32Allocator::push_back_move_move(
            &raw mut (*VectorDisassemblyChunk::index(&raw mut (*this).chunks, (*this).writing_chunk_index))
                .line_offsets,
            bytecode_offset as i32,
        );
        if VectorString16Allocator::size(
            &raw const (*VectorDisassemblyChunk::index(&raw mut (*this).chunks, (*this).writing_chunk_index)).lines,
        ) == Self::LINES_PER_CHUNK
        {
            (*this).writing_chunk_index = (*this).writing_chunk_index.wrapping_add(1);
        }
        (*this).total_number_of_lines = (*this).total_number_of_lines.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn total_number_of_lines(this: *mut Self) -> usize { (*this).total_number_of_lines }

    #[inline]
    pub unsafe fn has_next_chunk(this: *mut Self) -> bool {
        (*this).reading_chunk_index < VectorDisassemblyChunk::size(&raw const (*this).chunks)
    }

    #[inline]
    pub unsafe fn next_chunk(ret: *mut DisassemblyChunk, this: *mut Self) {
        let v = (*this).reading_chunk_index;
        (*this).reading_chunk_index = v.wrapping_add(1);
        *ret = DisassemblyChunk::new_move(VectorDisassemblyChunk::index(&raw mut (*this).chunks, v));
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
        type_info: std::ptr::null(),
        slots: DisassemblyCollectorImplVtable {
            reserve_line_count: DisassemblyCollectorImpl::reserve_line_count,
            add_line: DisassemblyCollectorImpl::add_line,
        },
    },));

impl V8DebuggerAgentImpl {
    pub unsafe fn disassemble_wasm_module(
        ret: *mut DispatchResponse,
        this: *mut Self,
        in_script_id: *const String16,
        out_stream_id: *mut optional_2<String16, OptionalMoveBaseString16>,
        out_total_number_of_lines: *mut i32,
        out_function_body_offsets: *mut UniquePtrI32Vector,
        out_chunk: *mut UniquePtrWasmDisassemblyChunk,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !Self::get_script_by_id(this, in_script_id, no_gc).is_null() {
                <shared_ptr<V8DebuggerScript>>::assign(
                    &raw mut script,
                    *UnorderedMapV8DebuggerScript::at(&raw mut (*this).m_scripts, in_script_id),
                );
            }
        }
        rt::scoped!(
            UniquePtrDisassemblyCollectorImpl,
            collector = make_unique::<DisassemblyCollectorImpl>(DisassemblyCollectorImpl::new())
        );
        rt::scoped!(VectorI32Allocator, function_body_offsets = VectorI32Allocator::new());
        if script.to_bool() {
            if !matches!(V8DebuggerScript::get_language(script.arrow()), V8DebuggerScriptLanguage::WebAssembly) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move_str(
                        t_2.p(),
                        {
                            add_str_move(t_3.p(), c"Script with id ".as_ptr(), {
                                String16::utf8(t.p(), in_script_id);
                                t.live()
                            });
                            t_3.live()
                        },
                        c" is not WebAssembly".as_ptr(),
                    );
                    DispatchResponse::invalid_params(ret, t_2.live());
                }
                return;
            }
            V8DebuggerScript::disassemble(
                script.arrow(),
                collector.get() as *mut DisassemblyCollector,
                &raw mut function_body_offsets,
            );
        } else {
            let cached_script_it = find_if::<DequeIteratorCachedScript, DisassembleWasmModuleClosure, 5>(
                deque::<CachedScript>::begin::<5>(&raw mut (*this).m_cached_scripts),
                deque::<CachedScript>::end::<5>(&raw mut (*this).m_cached_scripts),
                DisassembleWasmModuleClosure { in_script_id },
            );
            if crate::lib::deque::eq::<CachedScript>(
                cached_script_it,
                deque::<CachedScript>::end::<5>(&raw mut (*this).m_cached_scripts),
            ) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"No script for id: ".as_ptr(), {
                        String16::utf8(t.p(), in_script_id);
                        t.live()
                    });
                    DispatchResponse::invalid_params(ret, t_2.live());
                }
                return;
            }
            disassemble(
                vector_of::<VectorWasmType, u8>(&raw mut (*cached_script_it.arrow()).bytecode).to_u8_vector(),
                collector.get() as *mut DisassemblyCollector,
                &raw mut function_body_offsets,
            );
        }
        *out_total_number_of_lines = DisassemblyCollectorImpl::total_number_of_lines(collector.arrow()) as i32;
        UniquePtrI32Vector::assign_move_i32(
            out_function_body_offsets,
            &mut rt::scoped(make_unique::<VectorI32Allocator>(VectorI32Allocator::new_move(
                &raw mut function_body_offsets,
            )))
            .0,
        );
        // Even an empty module would disassemble to "(module)", never to zero lines.
        let mut chunk = rt::room!(DisassemblyChunk);
        DisassemblyCollectorImpl::next_chunk(&raw mut chunk, collector.arrow());
        let _chunk = rt::guard(&raw mut chunk);
        UniquePtrWasmDisassemblyChunk::assign_move::<(), ()>(
            out_chunk,
            &mut rt::scoped(WasmDisassemblyChunkBuilder::<6>::build(WasmDisassemblyChunkBuilder::<4>::set_lines(
                WasmDisassemblyChunkBuilder::<0>::set_bytecode_offsets(
                    &mut rt::scoped(WasmDisassemblyChunk::create()).0,
                    make_unique::<VectorI32Allocator>(VectorI32Allocator::new_move(&raw mut chunk.line_offsets)),
                ),
                make_unique::<VectorString16Allocator>(VectorString16Allocator::new_move(&raw mut chunk.lines)),
            )))
            .0,
        );
        if DisassemblyCollectorImpl::has_next_chunk(collector.arrow()) {
            rt::local!(stream_id, String16);
            let v = (*this).m_next_wasm_disassembly_stream_id;
            (*this).m_next_wasm_disassembly_stream_id = v.wrapping_add(1);
            String16::from_integer_usize(stream_id, v);
            let _stream_id = rt::guard(stream_id);
            optional_2::<String16, OptionalMoveBaseString16>::assign_v_ref_2(out_stream_id, stream_id);
            UniquePtrDisassemblyCollectorImpl::assign_move_unique_ptr_move(
                MapDisassemblyCollectorImpl::index_string16(&raw mut (*this).m_wasm_disassemblies, stream_id),
                &raw mut collector,
            );
        }
        DispatchResponse::success(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassembleWasmModuleClosure {
    pub in_script_id: *const String16,
}

impl DisassembleWasmModuleClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, cached_script: *const CachedScript) -> bool {
        String16::eq(&raw const (*cached_script).script_id, (*this).in_script_id)
    }
}

impl Call<CachedScript> for DisassembleWasmModuleClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, cached_script: *const CachedScript) -> bool {
        DisassembleWasmModuleClosure::call(this, cached_script)
    }
}

impl V8DebuggerAgentImpl {
    pub unsafe fn next_wasm_disassembly_chunk(
        ret: *mut DispatchResponse,
        this: *mut Self,
        in_stream_id: *const String16,
        out_chunk: *mut UniquePtrWasmDisassemblyChunk,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let it = MapDisassemblyCollectorImpl::find_3(&raw mut (*this).m_wasm_disassemblies, in_stream_id);
        if map::eq::<String16, UniquePtrDisassemblyCollectorImpl, TreeNodeDisassemblyCollectorImpl>(
            it,
            MapDisassemblyCollectorImpl::end(&raw mut (*this).m_wasm_disassemblies),
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c"No chunks available for stream ".as_ptr(), {
                    String16::utf8(t.p(), in_stream_id);
                    t.live()
                });
                DispatchResponse::invalid_params(ret, t_2.live());
            }
            return;
        }
        if DisassemblyCollectorImpl::has_next_chunk(
            (*__map_iterator::<TreeIteratorDisassemblyCollectorImpl>::arrow(&raw const it)).second.arrow(),
        ) {
            let mut chunk = rt::room!(DisassemblyChunk);
            DisassemblyCollectorImpl::next_chunk(
                &raw mut chunk,
                (*__map_iterator::<TreeIteratorDisassemblyCollectorImpl>::arrow(&raw const it)).second.arrow(),
            );
            let _chunk = rt::guard(&raw mut chunk);
            UniquePtrWasmDisassemblyChunk::assign_move::<(), ()>(
                out_chunk,
                &mut rt::scoped(WasmDisassemblyChunkBuilder::<6>::build(WasmDisassemblyChunkBuilder::<4>::set_lines(
                    WasmDisassemblyChunkBuilder::<0>::set_bytecode_offsets(
                        &mut rt::scoped(WasmDisassemblyChunk::create()).0,
                        make_unique::<VectorI32Allocator>(VectorI32Allocator::new_move(&raw mut chunk.line_offsets)),
                    ),
                    make_unique::<VectorString16Allocator>(VectorString16Allocator::new_move(&raw mut chunk.lines)),
                )))
                .0,
            );
        } else {
            UniquePtrWasmDisassemblyChunk::assign_move::<(), ()>(
                out_chunk,
                &mut rt::scoped(WasmDisassemblyChunkBuilder::<6>::build(WasmDisassemblyChunkBuilder::<4>::set_lines(
                    WasmDisassemblyChunkBuilder::<0>::set_bytecode_offsets(
                        &mut rt::scoped(WasmDisassemblyChunk::create()).0,
                        make_unique::<VectorI32Allocator>(VectorI32Allocator::new()),
                    ),
                    make_unique::<VectorString16Allocator>(VectorString16Allocator::new()),
                )))
                .0,
            );
            MapDisassemblyCollectorImpl::erase_tree_iterator_string16(&raw mut (*this).m_wasm_disassemblies, it);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_wasm_bytecode(
        ret: *mut DispatchResponse,
        this: *mut Self,
        script_id: *const String16,
        bytecode: *mut Binary,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !Self::get_script_by_id(this, script_id, no_gc).is_null() {
                <shared_ptr<V8DebuggerScript>>::assign(
                    &raw mut script,
                    *UnorderedMapV8DebuggerScript::at(&raw mut (*this).m_scripts, script_id),
                );
            }
        }
        if !script.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c"No script for id: ".as_ptr(), {
                    String16::utf8(t.p(), script_id);
                    t.live()
                });
                DispatchResponse::server_error(ret, t_2.live());
            }
            return;
        }
        rt::scoped!(VectorWasmType, bytes = VectorWasmType::new());
        if {
            rt::temp!(t, Maybe<VectorWasmType>);
            V8DebuggerScript::get_wasm_bytecode(t.p(), script.arrow(), WASM_BYTECODE_MAX_LENGTH);
            !Maybe::<VectorWasmType>::move_to(t.live(), &raw mut bytes)
        } {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                add_move_str(
                    t_3.p(),
                    {
                        add_str_move(t_2.p(), c"Script with id ".as_ptr(), {
                            String16::utf8(t.p(), script_id);
                            t.live()
                        });
                        t_2.live()
                    },
                    c" is not WebAssembly".as_ptr(),
                );
                DispatchResponse::server_error(ret, t_3.live());
            }
            return;
        }
        if VectorWasmType::empty(&raw const bytes) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    WASM_BYTECODE_EXCEEDS_TRANSFER_LIMIT.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        Binary::assign_move(
            bytecode,
            &mut rt::scoped(Binary::from_bytes(&mut rt::scoped(VectorWasmType::new_move(&raw mut bytes)).0)).0,
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn push_break_details(
        this: *mut Self,
        break_reason: *const String16,
        mut break_aux_data: UniquePtrDictionaryValue,
    ) {
        let _break_aux_data = rt::guard(&raw mut break_aux_data);
        {
            rt::temp!(t, pair<String16, UniquePtrDictionaryValue>);
            make_pair_unique_ptr_move::<String16, DictionaryValue, *const String16>(
                t.p(),
                break_reason,
                &raw mut break_aux_data,
            );
            VectorString16PairAllocator::push_back_move_string16(&raw mut (*this).m_break_reason, t.live());
        }
    }

    pub unsafe fn pop_break_details(this: *mut Self) {
        if VectorString16PairAllocator::empty(&raw const (*this).m_break_reason) {
            return;
        }
        VectorString16PairAllocator::pop_back_string16(&raw mut (*this).m_break_reason);
    }

    pub unsafe fn clear_break_details(this: *mut Self) {
        rt::scoped!(VectorString16PairAllocator, empty_break_reason = VectorString16PairAllocator::new());
        VectorString16PairAllocator::swap(&raw mut (*this).m_break_reason, &raw mut empty_break_reason);
    }

    pub unsafe fn schedule_pause_on_next_statement(
        this: *mut Self,
        break_reason: *const String16,
        mut data: UniquePtrDictionaryValue,
    ) {
        let _data = rt::guard(&raw mut data);
        if Self::is_paused(this) || !Self::accepts_pause(this, false) || !(*this).m_breakpoints_active {
            return;
        }
        if VectorString16PairAllocator::empty(&raw const (*this).m_break_reason) {
            V8Debugger::set_pause_on_next_call(
                (*this).m_debugger,
                true,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
            );
        }
        Self::push_break_details(this, break_reason, UniquePtrDictionaryValue::new_move(&raw mut data));
    }

    pub unsafe fn cancel_pause_on_next_statement(this: *mut Self) {
        if Self::is_paused(this) || !Self::accepts_pause(this, false) || !(*this).m_breakpoints_active {
            return;
        }
        if VectorString16PairAllocator::size(&raw const (*this).m_break_reason) == 1 {
            V8Debugger::set_pause_on_next_call(
                (*this).m_debugger,
                false,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
            );
        }
        Self::pop_break_details(this);
    }

    pub unsafe fn pause(ret: *mut DispatchResponse, this: *mut Self) {
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        if V8Debugger::is_in_instrumentation_pause((*this).m_debugger) {
            // If we are inside an instrumentation pause, remember the pause request
            // so that we can enter the requested pause once we are done
            // with the instrumentation.
            V8Debugger::request_pause_after_instrumentation((*this).m_debugger);
        } else if Self::is_paused(this) {
            // Ignore the pause request if we are already paused.
            DispatchResponse::success(ret);
            return;
        } else if V8Debugger::can_break_program((*this).m_debugger) {
            V8Debugger::interrupt_and_break(
                (*this).m_debugger,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
            );
        } else {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), *OTHER.p());
                Self::push_break_details(
                    this,
                    t.live(),
                    UniquePtrDictionaryValue::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                );
            }
            V8Debugger::set_pause_on_next_call(
                (*this).m_debugger,
                true,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn resume(ret: *mut DispatchResponse, this: *mut Self, terminate_on_resume: optional<bool>) {
        if !Self::is_paused(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_PAUSED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        if optional::<bool>::value_or(&raw const terminate_on_resume, &mut false)
            && !matches!(V8InspectorSessionImpl::client_trust_level((*this).m_session), ClientTrustLevel::FullyTrusted)
        {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"`terminateOnResume` is not allowed for untrusted clients".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        UnorderedMapI32PairVector::clear(&raw mut (*this).m_skip_list);
        {
            rt::temp!(t, String16);
            V8InspectorSessionImpl::release_object_group_string16((*this).m_session, {
                String16::construct_from_str(t.p(), BACKTRACE_OBJECT_GROUP.p() as *const i8);
                t.live()
            });
        }
        (*this).m_instrumentation_finished = true;
        V8Debugger::continue_program(
            (*this).m_debugger,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
            optional::<bool>::value_or(&raw const terminate_on_resume, &mut false),
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn step_over(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut in_skip_list: UniquePtrLocationRangeUniquePtrVector,
        mut in_enter_ranges: UniquePtrLocationRangeUniquePtrVector,
    ) {
        let _in_skip_list = rt::guard(&raw mut in_skip_list);
        let _in_enter_ranges = rt::guard(&raw mut in_enter_ranges);
        if !Self::is_paused(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_PAUSED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        // Only update the lists once both are valid.
        rt::scoped!(UnorderedMapI32PairVector, skip_list = UnorderedMapI32PairVector::new());
        rt::scoped!(UnorderedMapI32PairVector, enter_ranges = UnorderedMapI32PairVector::new());
        if in_skip_list.to_bool() {
            Self::process_location_ranges(ret, this, in_skip_list.deref(), &raw mut skip_list);
            let _res = rt::guard(ret);
            if DispatchResponse::is_error(ret) {
                core::mem::forget(_res);
                return;
            }
        }
        if in_enter_ranges.to_bool() {
            Self::process_location_ranges(ret, this, in_enter_ranges.deref(), &raw mut enter_ranges);
            let _res = rt::guard(ret);
            if DispatchResponse::is_error(ret) {
                core::mem::forget(_res);
                return;
            }
        }
        UnorderedMapI32PairVector::assign_move(&raw mut (*this).m_skip_list, &raw mut skip_list);
        UnorderedMapI32PairVector::assign_move(&raw mut (*this).m_enter_ranges, &raw mut enter_ranges);
        {
            rt::temp!(t, String16);
            V8InspectorSessionImpl::release_object_group_string16((*this).m_session, {
                String16::construct_from_str(t.p(), BACKTRACE_OBJECT_GROUP.p() as *const i8);
                t.live()
            });
        }
        (*this).m_instrumentation_finished = true;
        V8Debugger::step_over_statement(
            (*this).m_debugger,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
            !UnorderedMapI32PairVector::empty(&raw const (*this).m_enter_ranges),
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn step_into(
        ret: *mut DispatchResponse,
        this: *mut Self,
        in_break_on_async_call: optional<bool>,
        mut in_skip_list: UniquePtrLocationRangeUniquePtrVector,
    ) {
        let _in_skip_list = rt::guard(&raw mut in_skip_list);
        if !Self::is_paused(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_PAUSED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        if in_skip_list.to_bool() {
            Self::process_location_ranges(ret, this, in_skip_list.deref(), &raw mut (*this).m_skip_list);
            let _res = rt::guard(ret);
            if DispatchResponse::is_error(ret) {
                core::mem::forget(_res);
                return;
            }
        } else {
            UnorderedMapI32PairVector::clear(&raw mut (*this).m_skip_list);
        }
        {
            rt::temp!(t, String16);
            V8InspectorSessionImpl::release_object_group_string16((*this).m_session, {
                String16::construct_from_str(t.p(), BACKTRACE_OBJECT_GROUP.p() as *const i8);
                t.live()
            });
        }
        (*this).m_instrumentation_finished = true;
        V8Debugger::step_into_statement(
            (*this).m_debugger,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
            optional::<bool>::value_or(&raw const in_break_on_async_call, &mut false),
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn step_out(ret: *mut DispatchResponse, this: *mut Self) {
        if !Self::is_paused(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_PAUSED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        UnorderedMapI32PairVector::clear(&raw mut (*this).m_skip_list);
        {
            rt::temp!(t, String16);
            V8InspectorSessionImpl::release_object_group_string16((*this).m_session, {
                String16::construct_from_str(t.p(), BACKTRACE_OBJECT_GROUP.p() as *const i8);
                t.live()
            });
        }
        (*this).m_instrumentation_finished = true;
        V8Debugger::step_out_of_function(
            (*this).m_debugger,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn pause_on_async_call(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut in_parent_stack_trace_id: UniquePtrStackTraceId_2,
    ) {
        let _in_parent_stack_trace_id = rt::guard(&raw mut in_parent_stack_trace_id);
        // Deprecated, just return OK.
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_pause_on_exceptions(
        ret: *mut DispatchResponse,
        this: *mut Self,
        string_pause_state: *const String16,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let mut pause_state = ExceptionBreakState::NoBreakOnException;
        if {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"none".as_ptr());
            String16::eq(string_pause_state, t.live())
        } {
            pause_state = ExceptionBreakState::NoBreakOnException;
        } else if {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"all".as_ptr());
            String16::eq(string_pause_state, t.live())
        } {
            pause_state = ExceptionBreakState::BreakOnAnyException;
        } else if {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"caught".as_ptr());
            String16::eq(string_pause_state, t.live())
        } {
            pause_state = ExceptionBreakState::BreakOnCaughtException;
        } else if {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"uncaught".as_ptr());
            String16::eq(string_pause_state, t.live())
        } {
            pause_state = ExceptionBreakState::BreakOnUncaughtException;
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c"Unknown pause on exceptions mode: ".as_ptr(), {
                    String16::utf8(t.p(), string_pause_state);
                    t.live()
                });
                DispatchResponse::server_error(ret, t_2.live());
            }
            return;
        }
        Self::set_pause_on_exceptions_impl(this, pause_state as i32);
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_pause_on_exceptions_impl(this: *mut Self, pause_state: i32) {
        // TODO(dgozman): this changes the global state and forces all context groups
        // to pause. We should make this flag be per-context-group.
        V8Debugger::set_pause_on_exceptions_state(
            (*this).m_debugger,
            ExceptionBreakState::exception_break_state(pause_state as u32),
        );
        {
            rt::temp!(t, String16);
            DictionaryValue::set_integer(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), PAUSE_ON_EXCEPTIONS_STATE.p() as *const i8);
                    t.live()
                },
                pause_state,
            );
        }
    }

    pub unsafe fn evaluate_on_call_frame(
        ret: *mut DispatchResponse,
        this: *mut Self,
        call_frame_id: *const String16,
        expression: *const String16,
        object_group: *mut optional_2<String16, OptionalMoveBaseString16>,
        include_command_line_api: optional<bool>,
        silent: optional<bool>,
        return_by_value: optional<bool>,
        generate_preview: optional<bool>,
        throw_on_side_effect: optional<bool>,
        mut timeout: optional<f64>,
        mut scope_number: optional<i32>,
        result: *mut UniquePtrRemoteObject_2,
        exception_details: *mut UniquePtrExceptionDetails,
    ) {
        if !Self::is_paused(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_PAUSED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::object!(scope = CallFrameScope::construct((*this).m_session, call_frame_id));
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        if optional::<bool>::value_or(&raw const include_command_line_api, &mut false) {
            InjectedScriptScope::install_command_line_api(scope as *mut InjectedScriptScope);
            if TryCatch::has_caught(InjectedScriptScope::try_catch(scope as *const InjectedScriptScope)) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Failed to install command line API".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
        }
        if optional::<bool>::value_or(&raw const silent, &mut false) {
            InjectedScriptScope::ignore_exceptions_and_mute_console(scope as *mut InjectedScriptScope);
        }
        let frame_ordinal = CallFrameScope::frame_ordinal(scope) as i32;
        rt::scoped!(UniquePtrStackTraceIterator, it = StackTraceIterator::create((*this).m_isolate, frame_ordinal));
        let object = it.arrow() as *const StackTraceIterator;
        if DebugStackTraceIterator::done(object as *const DebugStackTraceIterator) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Could not find call frame with given id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        if scope_number.base.base.base.base.base.has_value() {
            let object_2 = it.arrow() as *const StackTraceIterator;
            rt::scoped!(
                UniquePtrScopeIterator,
                scope_iterator =
                    DebugStackTraceIterator::get_scope_iterator(object_2 as *const DebugStackTraceIterator)
            );
            let mut number = *optional::<i32>::value_mut(&raw mut scope_number);
            while !{
                let object_3 = scope_iterator.arrow();
                ((**(object_3 as *const *const ScopeIteratorVtable)).done)(object_3)
            } && number > 0
            {
                number -= 1;
                let object_3 = scope_iterator.arrow();
                ((**(object_3 as *const *const ScopeIteratorVtable)).advance)(object_3);
            }
            if number != 0 || {
                let object_3 = scope_iterator.arrow();
                ((**(object_3 as *const *const ScopeIteratorVtable)).done)(object_3)
            } {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Could not find scope with given number".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
        }
        let maybe_result_value: MaybeLocal<Value> = {
            rt::object!(evaluate_scope = EvaluateScope::construct(scope as *const InjectedScriptScope));
            if timeout.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, DispatchResponse);
                    EvaluateScope::set_timeout(
                        t.p(),
                        evaluate_scope,
                        *optional::<f64>::value_mut(&raw mut timeout) / 1000.0,
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
            }
            let object_2 = it.arrow();
            DebugStackTraceIterator::evaluate(
                object_2 as *mut DebugStackTraceIterator,
                to_v8_string((*this).m_isolate, expression),
                optional::<bool>::value_or(&raw const throw_on_side_effect, &mut false),
                optional::<i32>::value_or(&raw const scope_number, &mut 0),
            )
        };
        // Re-initialize after running client's code, as it could have destroyed
        // context or session.
        {
            rt::temp!(t, DispatchResponse);
            InjectedScriptScope::initialize(t.p(), scope as *mut InjectedScriptScope);
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        let mut wrap_options = rt::room!(WrapOptions);
        if optional::<bool>::value_or(&raw const generate_preview, &mut false) {
            WrapOptions::construct_move(
                &raw mut wrap_options,
                &mut rt::scoped(WrapOptions {
                    mode: WrapMode::Preview,
                    serialization_options: WrapSerializationOptions {
                        max_depth: MAX_INT,
                        additional_parameters: Global::<Object>::new(),
                    },
                })
                .0,
            );
        } else {
            WrapOptions::construct_move(
                &raw mut wrap_options,
                &mut rt::scoped(WrapOptions {
                    mode: WrapMode::IdOnly,
                    serialization_options: WrapSerializationOptions {
                        max_depth: MAX_INT,
                        additional_parameters: Global::<Object>::new(),
                    },
                })
                .0,
            );
        }
        let _wrap_options = rt::guard(&raw mut wrap_options);
        if optional::<bool>::value_or(&raw const return_by_value, &mut false) {
            {
                rt::temp!(t, WrapOptions);
                rt::temp!(t_2, WrapOptions);
                WrapOptions::construct_move(t_2.p(), {
                    *t.p() = WrapOptions {
                        mode: WrapMode::Json,
                        serialization_options: WrapSerializationOptions {
                            max_depth: MAX_INT,
                            additional_parameters: Global::<Object>::new(),
                        },
                    };
                    t.live()
                });
                WrapOptions::assign_move(&raw mut wrap_options, t_2.live());
            }
        }
        {
            rt::temp!(t, String16);
            InjectedScript::wrap_evaluate_result(
                ret,
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                maybe_result_value,
                InjectedScriptScope::try_catch(scope as *const InjectedScriptScope),
                {
                    optional_2::<String16, OptionalMoveBaseString16>::value_or_i8_array(
                        t.p(),
                        object_group,
                        rt::EMPTY.as_ptr() as *const [i8; 1],
                    );
                    t.live()
                },
                &raw const wrap_options,
                optional::<bool>::value_or(&raw const throw_on_side_effect, &mut false),
                result,
                exception_details,
            );
        }
    }

    pub unsafe fn set_variable_value(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut scope_number: i32,
        variable_name: *const String16,
        mut new_value_argument: UniquePtrCallArgument,
        call_frame_id: *const String16,
    ) {
        let _new_value_argument = rt::guard(&raw mut new_value_argument);
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        if !Self::is_paused(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_PAUSED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::object!(scope = CallFrameScope::construct((*this).m_session, call_frame_id));
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        let mut new_value = Local::<Value>::new();
        {
            rt::temp!(t, DispatchResponse);
            InjectedScript::resolve_call_argument(
                t.p(),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                new_value_argument.get(),
                &raw mut new_value,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        let frame_ordinal = CallFrameScope::frame_ordinal(scope) as i32;
        rt::scoped!(UniquePtrStackTraceIterator, it = StackTraceIterator::create((*this).m_isolate, frame_ordinal));
        let object = it.arrow() as *const StackTraceIterator;
        if DebugStackTraceIterator::done(object as *const DebugStackTraceIterator) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Could not find call frame with given id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let object_2 = it.arrow() as *const StackTraceIterator;
        rt::scoped!(
            UniquePtrScopeIterator,
            scope_iterator = DebugStackTraceIterator::get_scope_iterator(object_2 as *const DebugStackTraceIterator)
        );
        while !{
            let object_3 = scope_iterator.arrow();
            ((**(object_3 as *const *const ScopeIteratorVtable)).done)(object_3)
        } && scope_number > 0
        {
            scope_number -= 1;
            let object_3 = scope_iterator.arrow();
            ((**(object_3 as *const *const ScopeIteratorVtable)).advance)(object_3);
        }
        if scope_number != 0 || {
            let object_3 = scope_iterator.arrow();
            ((**(object_3 as *const *const ScopeIteratorVtable)).done)(object_3)
        } {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Could not find scope with given number".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let object_3 = scope_iterator.arrow();
        if !((**(object_3 as *const *const ScopeIteratorVtable)).set_variable_value)(
            object_3,
            rt::same_bytes(to_v8_string((*this).m_isolate, variable_name)),
            rt::same_bytes(new_value),
        ) || TryCatch::has_caught(InjectedScriptScope::try_catch(scope as *const InjectedScriptScope))
        {
            DispatchResponse::internal_error(ret);
            return;
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_return_value(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut protocol_new_value: UniquePtrCallArgument,
    ) {
        let _protocol_new_value = rt::guard(&raw mut protocol_new_value);
        if !Self::enabled(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        if !Self::is_paused(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_PAUSED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
        rt::scoped!(UniquePtrStackTraceIterator, iterator = StackTraceIterator::create((*this).m_isolate, 0));
        let object = iterator.arrow() as *const StackTraceIterator;
        if DebugStackTraceIterator::done(object as *const DebugStackTraceIterator) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Could not find top call frame".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let object_2 = iterator.arrow() as *const StackTraceIterator;
        if DebugStackTraceIterator::get_return_value(object_2 as *const DebugStackTraceIterator).base.base.is_empty() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Could not update return value at non-return position".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::object!(
            scope = InjectedScriptContextScope::construct((*this).m_session, {
                let object_3 = iterator.arrow() as *const StackTraceIterator;
                DebugStackTraceIterator::get_context_id(object_3 as *const DebugStackTraceIterator)
            })
        );
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        let mut new_value = Local::<Value>::new();
        {
            rt::temp!(t, DispatchResponse);
            InjectedScript::resolve_call_argument(
                t.p(),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                protocol_new_value.get(),
                &raw mut new_value,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        set_return_value((*this).m_isolate, new_value);
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_async_call_stack_depth(ret: *mut DispatchResponse, this: *mut Self, depth: i32) {
        if !Self::enabled(this)
            && !V8RuntimeAgentImpl::enabled(V8InspectorSessionImpl::runtime_agent((*this).m_session))
        {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    DEBUGGER_NOT_ENABLED.p() as *const i8,
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_integer(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), ASYNC_CALL_STACK_DEPTH.p() as *const i8);
                    t.live()
                },
                depth,
            );
        }
        V8Debugger::set_async_call_stack_depth((*this).m_debugger, this, depth);
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_blackbox_patterns(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut patterns: UniquePtrString16Vector,
        skip_anonymous: optional<bool>,
    ) {
        let _patterns = rt::guard(&raw mut patterns);
        (*this).m_skip_anonymous_scripts = optional::<bool>::value_or(&raw const skip_anonymous, &mut false);
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), SKIP_ANONYMOUS_SCRIPTS.p() as *const i8);
                    t.live()
                },
                (*this).m_skip_anonymous_scripts,
            );
        }
        if VectorString16Allocator::empty(patterns.arrow()) {
            UniquePtrV8Regex::assign_mutrtcvoid_mutrtcvoid(
                &raw mut (*this).m_blackbox_pattern,
                std::ptr::null_mut::<rt::c_void>(),
            );
            Self::reset_blackboxed_state_cache(this);
            {
                rt::temp!(t, String16);
                DictionaryValue::remove((*this).m_state, {
                    String16::construct_from_str(t.p(), BLACKBOX_PATTERN.p() as *const i8);
                    t.live()
                });
            }
            DispatchResponse::success(ret);
            return;
        }
        rt::object!(pattern_builder = String16Builder::construct());
        String16Builder::append_i8(pattern_builder, b'(' as i8);
        let mut i: usize = 0;
        while i < VectorString16Allocator::size(patterns.arrow()).wrapping_sub(1) {
            String16Builder::append(pattern_builder, VectorString16Allocator::index(patterns.deref(), i));
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"|".as_ptr());
                String16Builder::append(pattern_builder, t.live());
            }
            i += 1;
        }
        String16Builder::append(pattern_builder, VectorString16Allocator::back(patterns.arrow()));
        String16Builder::append_i8(pattern_builder, b')' as i8);
        rt::object!(String16, pattern = String16Builder::to_string(pattern_builder));
        rt::object!(DispatchResponse, response = Self::set_blackbox_pattern(this, pattern));
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        Self::reset_blackboxed_state_cache(this);
        {
            rt::temp!(t, String16);
            DictionaryValue::set_string(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), BLACKBOX_PATTERN.p() as *const i8);
                    t.live()
                },
                pattern,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_blackbox_execution_contexts(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut unique_ids: UniquePtrString16Vector,
    ) {
        let _unique_ids = rt::guard(&raw mut unique_ids);
        UnorderedSetString16::clear(&raw mut (*this).m_blackboxed_execution_contexts);
        let range = unique_ids.deref();
        for unique_id in rt::each(VectorString16Allocator::begin(range).__i, VectorString16Allocator::end(range).__i) {
            UnorderedSetString16::insert_x(&raw mut (*this).m_blackboxed_execution_contexts, unique_id);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_blackbox_pattern(ret: *mut DispatchResponse, this: *mut Self, pattern: *const String16) {
        // * caseSensitive
        // * multiline
        let p = rt::operator_new(size_of::<V8Regex>()) as *mut V8Regex;
        V8Regex::construct(p, (*this).m_inspector, pattern, true, false);
        rt::scoped!(UniquePtrV8Regex, regex = UniquePtrV8Regex::with_p(p));
        if !V8Regex::is_valid(regex.arrow()) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c"Pattern parser error: ".as_ptr(), {
                    String16::utf8(t.p(), V8Regex::error_message(regex.arrow()));
                    t.live()
                });
                DispatchResponse::server_error(ret, t_2.live());
            }
            return;
        }
        UniquePtrV8Regex::assign_move_unique_ptr_move(&raw mut (*this).m_blackbox_pattern, &raw mut regex);
        DispatchResponse::success(ret);
    }

    pub unsafe fn reset_blackboxed_state_cache(this: *mut Self) {
        let mut begin = UnorderedMapV8DebuggerScript::begin(&raw mut (*this).m_scripts);
        let end = UnorderedMapV8DebuggerScript::end(&raw mut (*this).m_scripts);
        while !eq::<String16, shared_ptr<V8DebuggerScript>>(begin, end) {
            let it = begin.deref() as *const PairString16Const;
            V8DebuggerScript::reset_blackboxed_state_cache((*it).second.arrow());
            __hash_map_iterator::<HashIteratorString16HashValueTypeHashNodePtr>::inc(&raw mut begin);
        }
    }

    pub unsafe fn set_blackboxed_ranges(
        ret: *mut DispatchResponse,
        this: *mut Self,
        script_id: *const String16,
        mut in_positions: UniquePtrScriptPositionUniquePtrVector,
    ) {
        let _in_positions = rt::guard(&raw mut in_positions);
        rt::scoped!(shared_ptr<V8DebuggerScript>, script = <shared_ptr<V8DebuggerScript>>::new());
        {
            rt::object!(no_gc = DisallowGarbageCollectionScope::construct());
            if !Self::get_script_by_id(this, script_id, no_gc).is_null() {
                <shared_ptr<V8DebuggerScript>>::assign(
                    &raw mut script,
                    *UnorderedMapV8DebuggerScript::at(&raw mut (*this).m_scripts, script_id),
                );
            }
        }
        if !script.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"No script with passed id.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        if VectorScriptPosition::empty(in_positions.arrow()) {
            UnorderedMapI32PairVector::erase_k(&raw mut (*this).m_blackboxed_positions, script_id);
            V8DebuggerScript::reset_blackboxed_state_cache(script.arrow());
            DispatchResponse::success(ret);
            return;
        }
        rt::scoped!(VectorI32PairAllocatorI32, positions = VectorI32PairAllocatorI32::new());
        VectorI32PairAllocatorI32::reserve(&raw mut positions, VectorScriptPosition::size(in_positions.arrow()));
        let range = in_positions.deref();
        for position in rt::each(VectorScriptPosition::begin(range).__i, VectorScriptPosition::end(range).__i) {
            is_valid_position(ret, (*position).get());
            let _res = rt::guard(ret);
            if DispatchResponse::is_error(ret) {
                core::mem::forget(_res);
                return;
            }
            VectorI32PairAllocatorI32::push_back_move_move(
                &raw mut positions,
                make_pair::<i32, i32>(
                    ScriptPosition::get_line_number((*position).arrow()),
                    ScriptPosition::get_column_number((*position).arrow()),
                ),
            );
        }
        rt::object!(DispatchResponse, res = is_valid_range_of_positions(&raw const positions));
        if DispatchResponse::is_error(res) {
            DispatchResponse::construct_move(ret, res);
            return;
        }
        VectorI32PairAllocatorI32::assign_x_pair_vector(
            UnorderedMapI32PairVector::index(&raw mut (*this).m_blackboxed_positions, script_id),
            &raw const positions,
        );
        V8DebuggerScript::reset_blackboxed_state_cache(script.arrow());
        DispatchResponse::success(ret);
    }

    pub unsafe fn current_call_frames(
        ret: *mut DispatchResponse,
        this: *mut Self,
        result: *mut UniquePtrCallFrameUniquePtrVector,
    ) {
        if !Self::is_paused(this) {
            UniquePtrCallFrameUniquePtrVector::assign_move_vector_unique_ptr_move(
                result,
                &mut rt::scoped(make_unique::<VectorCallFrame>(VectorCallFrame::new())).0,
            );
            DispatchResponse::success(ret);
            return;
        }
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        UniquePtrCallFrameUniquePtrVector::assign_move_vector_unique_ptr_move(
            result,
            &mut rt::scoped(make_unique::<VectorCallFrame>(VectorCallFrame::new())).0,
        );
        rt::scoped!(UniquePtrStackTraceIterator, iterator = StackTraceIterator::create((*this).m_isolate, 0));
        let mut frame_ordinal: i32 = 0;
        while !{
            let object = iterator.arrow() as *const StackTraceIterator;
            DebugStackTraceIterator::done(object as *const DebugStackTraceIterator)
        } {
            {
                let object = iterator.arrow() as *const StackTraceIterator;
                let context_id: i32 = DebugStackTraceIterator::get_context_id(object as *const DebugStackTraceIterator);
                rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
                rt::scoped!(shared_ptr<InspectedContext>, inspected_context = <shared_ptr<InspectedContext>>::new());
                if context_id != 0 {
                    {
                        rt::temp!(t, DispatchResponse);
                        V8InspectorSessionImpl::find_injected_script(
                            t.p(),
                            (*this).m_session,
                            context_id,
                            &raw mut injected_script,
                            &raw mut inspected_context,
                        );
                        t.live();
                    }
                }
                rt::object!(
                    String16,
                    call_frame_id = RemoteCallFrameId::serialize(
                        V8InspectorSessionImpl::isolate_id((*this).m_session),
                        context_id,
                        frame_ordinal
                    )
                );
                let object_2 = iterator.arrow() as *const StackTraceIterator;
                let loc: Location =
                    DebugStackTraceIterator::get_source_location(object_2 as *const DebugStackTraceIterator);
                rt::scoped!(UniquePtrScopeUniquePtrVector, scopes = UniquePtrScopeUniquePtrVector::new());
                let object_3 = iterator.arrow() as *const StackTraceIterator;
                rt::scoped!(
                    UniquePtrScopeIterator,
                    scope_iterator =
                        DebugStackTraceIterator::get_scope_iterator(object_3 as *const DebugStackTraceIterator)
                );
                build_scopes(ret, (*this).m_isolate, scope_iterator.get(), injected_script.get(), &raw mut scopes);
                let _res = rt::guard(ret);
                if !DispatchResponse::is_success(ret) {
                    core::mem::forget(_res);
                    return;
                }
                rt::scoped!(UniquePtrRemoteObject_2, protocol_receiver = UniquePtrRemoteObject_2::new());
                if injected_script.to_bool() {
                    let mut receiver = Local::<Value>::new();
                    let object_4 = iterator.arrow() as *const StackTraceIterator;
                    if MaybeLocal::<Value>::to_local(
                        &DebugStackTraceIterator::get_receiver(object_4 as *const DebugStackTraceIterator),
                        &raw mut receiver,
                    ) {
                        {
                            rt::temp!(t, String16);
                            rt::temp!(t_2, WrapOptions);
                            rt::temp!(t_3, WrapOptions);
                            rt::temp!(t_4, DispatchResponse);
                            InjectedScript::wrap_object(
                                t_4.p(),
                                injected_script.arrow(),
                                receiver,
                                {
                                    String16::construct_from_str(t.p(), BACKTRACE_OBJECT_GROUP.p() as *const i8);
                                    t.live()
                                },
                                {
                                    WrapOptions::construct_move(t_3.p(), {
                                        *t_2.p() = WrapOptions {
                                            mode: WrapMode::IdOnly,
                                            serialization_options: WrapSerializationOptions {
                                                max_depth: MAX_INT,
                                                additional_parameters: Global::<Object>::new(),
                                            },
                                        };
                                        t_2.live()
                                    });
                                    t_3.live()
                                },
                                &raw mut protocol_receiver,
                            );
                            DispatchResponse::assign_move(ret, t_4.live());
                        }
                        if !DispatchResponse::is_success(ret) {
                            core::mem::forget(_res);
                            return;
                        }
                    }
                }
                if !protocol_receiver.to_bool() {
                    {
                        rt::temp!(t, RemoteObjectBuilder<0>);
                        rt::temp!(t_2, String16);
                        rt::temp!(t_3, UniquePtrRemoteObject_2);
                        *t.p() = RemoteObject::create();
                        *t_3.p() = RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<0>::set_type(t.live(), {
                            String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_UNDEFINED.p());
                            t_2.live()
                        }));
                        UniquePtrRemoteObject_2::assign_move::<(), ()>(&raw mut protocol_receiver, t_3.live());
                    }
                }
                let object_4 = iterator.arrow() as *const StackTraceIterator;
                let script: Local<Script> =
                    DebugStackTraceIterator::get_script(object_4 as *const DebugStackTraceIterator);
                rt::scoped!(
                    UniquePtrLocation,
                    location = {
                        rt::temp!(t, LocationBuilder<0>);
                        rt::temp!(t_2, String16);
                        *t.p() = Debugger::Location::create();
                        LocationBuilder::<6>::build(LocationBuilder::<6>::set_column_number(
                            LocationBuilder::<2>::set_line_number(
                                LocationBuilder::<0>::set_script_id(t.live(), {
                                    String16::from_integer(
                                        t_2.p(),
                                        Script::id(Local::<Script>::arrow(&raw const script)),
                                    );
                                    t_2.live()
                                }),
                                Location::get_line_number(&raw const loc),
                            ),
                            Location::get_column_number(&raw const loc),
                        ))
                    }
                );
                rt::scoped!(
                    UniquePtrCallFrame,
                    frame = {
                        rt::temp!(t, CallFrameBuilder<0>);
                        rt::temp!(t_2, String16);
                        rt::temp!(t_3, String16);
                        *t.p() = CallFrame::create();
                        CallFrameBuilder::<126>::build(CallFrameBuilder::<126>::set_can_be_restarted(
                            CallFrameBuilder::<62>::set_this(
                                CallFrameBuilder::<30>::set_scope_chain(
                                    CallFrameBuilder::<14>::set_url(
                                        CallFrameBuilder::<6>::set_location(
                                            CallFrameBuilder::<2>::set_function_name(
                                                CallFrameBuilder::<0>::set_call_frame_id(t.live(), call_frame_id),
                                                {
                                                    to_protocol_string(t_2.p(), (*this).m_isolate, {
                                                        let object_5 = iterator.arrow() as *const StackTraceIterator;
                                                        DebugStackTraceIterator::get_function_debug_name(
                                                            object_5 as *const DebugStackTraceIterator,
                                                        )
                                                    });
                                                    t_2.live()
                                                },
                                            ),
                                            UniquePtrLocation::new_move(&raw mut location),
                                        ),
                                        {
                                            String16::construct(t_3.p());
                                            t_3.live()
                                        },
                                    ),
                                    UniquePtrScopeUniquePtrVector::new_move(&raw mut scopes),
                                ),
                                UniquePtrRemoteObject_2::new_move(&raw mut protocol_receiver),
                            ),
                            {
                                let object_5 = iterator.arrow() as *const StackTraceIterator;
                                DebugStackTraceIterator::can_be_restarted(object_5 as *const DebugStackTraceIterator)
                            },
                        ))
                    }
                );
                let object_5 = iterator.arrow() as *const StackTraceIterator;
                let func_loc: Location =
                    DebugStackTraceIterator::get_function_location(object_5 as *const DebugStackTraceIterator);
                if !Location::is_empty(&raw const func_loc) {
                    {
                        rt::temp!(t, LocationBuilder<0>);
                        rt::temp!(t_2, String16);
                        CallFrame::set_function_location(
                            frame.arrow(),
                            LocationBuilder::<6>::build(LocationBuilder::<6>::set_column_number(
                                LocationBuilder::<2>::set_line_number(
                                    LocationBuilder::<0>::set_script_id(
                                        {
                                            *t.p() = Debugger::Location::create();
                                            t.live()
                                        },
                                        {
                                            String16::from_integer(
                                                t_2.p(),
                                                Script::id(Local::<Script>::arrow(&raw const script)),
                                            );
                                            t_2.live()
                                        },
                                    ),
                                    Location::get_line_number(&raw const func_loc),
                                ),
                                Location::get_column_number(&raw const func_loc),
                            )),
                        );
                    }
                }
                let object_6 = iterator.arrow() as *const StackTraceIterator;
                let return_value: Local<Value> =
                    DebugStackTraceIterator::get_return_value(object_6 as *const DebugStackTraceIterator);
                if !return_value.base.base.is_empty() && injected_script.to_bool() {
                    rt::scoped!(UniquePtrRemoteObject_2, value = UniquePtrRemoteObject_2::new());
                    {
                        rt::temp!(t, String16);
                        rt::temp!(t_2, WrapOptions);
                        rt::temp!(t_3, WrapOptions);
                        rt::temp!(t_4, DispatchResponse);
                        InjectedScript::wrap_object(
                            t_4.p(),
                            injected_script.arrow(),
                            return_value,
                            {
                                String16::construct_from_str(t.p(), BACKTRACE_OBJECT_GROUP.p() as *const i8);
                                t.live()
                            },
                            {
                                WrapOptions::construct_move(t_3.p(), {
                                    *t_2.p() = WrapOptions {
                                        mode: WrapMode::IdOnly,
                                        serialization_options: WrapSerializationOptions {
                                            max_depth: MAX_INT,
                                            additional_parameters: Global::<Object>::new(),
                                        },
                                    };
                                    t_2.live()
                                });
                                t_3.live()
                            },
                            &raw mut value,
                        );
                        DispatchResponse::assign_move(ret, t_4.live());
                    }
                    if !DispatchResponse::is_success(ret) {
                        core::mem::forget(_res);
                        return;
                    }
                    CallFrame::set_return_value(frame.arrow(), UniquePtrRemoteObject_2::new_move(&raw mut value));
                }
                VectorCallFrame::emplace_back_13::<*mut UniquePtrCallFrame>((*result).arrow(), &raw mut frame);
            }
            let object = iterator.arrow();
            DebugStackTraceIterator::advance(object as *mut DebugStackTraceIterator);
            frame_ordinal = frame_ordinal.wrapping_add(1);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn current_async_stack_trace(this: *mut Self) -> UniquePtrStackTrace_2 {
        rt::scoped!(shared_ptr<AsyncStackTrace>, async_parent = V8Debugger::current_async_parent((*this).m_debugger));
        if !async_parent.to_bool() {
            return UniquePtrStackTrace_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        AsyncStackTrace::build_inspector_object(
            async_parent.arrow(),
            (*this).m_debugger,
            V8Debugger::max_async_call_chain_depth((*this).m_debugger).wrapping_sub(1),
        )
    }

    pub unsafe fn current_external_stack_trace(this: *mut Self) -> UniquePtrStackTraceId_2 {
        let external_parent = V8Debugger::current_external_parent((*this).m_debugger);
        if V8StackTraceId::is_invalid(&raw const external_parent) {
            return UniquePtrStackTraceId_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        {
            let mut t = rt::room!(V8DebuggerId);
            rt::temp!(t_3, StackTraceIdBuilder<0>);
            rt::temp!(t_4, String16);
            rt::temp!(t_2, String16);
            *t_3.p() = StackTraceId::create();
            StackTraceIdBuilder::<2>::build(StackTraceIdBuilder::<2>::set_debugger_id(
                StackTraceIdBuilder::<0>::set_id(t_3.live(), {
                    stack_trace_id_to_string(t_4.p(), external_parent.id);
                    t_4.live()
                }),
                {
                    V8DebuggerId::to_string(t_2.p(), {
                        V8DebuggerId::construct(&raw mut t, external_parent.debugger_id);
                        &raw mut t
                    });
                    t_2.live()
                },
            ))
        }
    }

    pub unsafe fn is_paused(this: *const Self) -> bool {
        V8Debugger::is_paused_in_context_group(
            (*this).m_debugger,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        )
    }
}

pub unsafe fn get_script_language(ret: *mut String16, script: *const V8DebuggerScript) {
    match V8DebuggerScript::get_language(script) {
        V8DebuggerScriptLanguage::WebAssembly => {
            String16::construct_from_str(ret, WEB_ASSEMBLY.p() as *const i8);
        }
        V8DebuggerScriptLanguage::JavaScript => {
            String16::construct_from_str(ret, JAVA_SCRIPT.p() as *const i8);
        }
    }
}

pub unsafe fn get_debug_symbol_type_name(type_: DebugSymbolsType) -> *const i8 {
    match type_ {
        DebugSymbolsType::SourceMap => *SOURCE_MAP.p(),
        DebugSymbolsType::EmbeddedDWARF => *EMBEDDED_DWARF.p(),
        DebugSymbolsType::ExternalDWARF => *EXTERNAL_DWARF.p(),
    }
}

pub unsafe fn get_debug_symbols(
    script: *const V8DebuggerScript,
    debug_symbols: *mut UniquePtrDebugSymbolsUniquePtrVector,
) {
    rt::object!(VectorDebugSymbolsAllocator, v8_script_debug_symbols = V8DebuggerScript::get_debug_symbols(script));
    UniquePtrDebugSymbolsUniquePtrVector::assign_move_vector_unique_ptr_move(
        debug_symbols,
        &mut rt::scoped(make_unique::<VectorDebugSymbolsUniquePtrAllocator>(
            VectorDebugSymbolsUniquePtrAllocator::new(),
        ))
        .0,
    );
    let mut i: usize = 0;
    while i < VectorDebugSymbolsAllocator::size(v8_script_debug_symbols) {
        {
            let symbol = VectorDebugSymbolsAllocator::index(v8_script_debug_symbols, i);
            rt::scoped!(
                UniquePtrDebugSymbols,
                protocol_debug_symbol = {
                    rt::temp!(t, DebugSymbolsBuilder<0>);
                    rt::temp!(t_2, String16);
                    *t.p() = DebugSymbols::create();
                    DebugSymbolsBuilder::<2>::build(DebugSymbolsBuilder::<0>::set_type(t.live(), {
                        String16::construct_from_str(t_2.p(), get_debug_symbol_type_name((*symbol).type_));
                        t_2.live()
                    }))
                }
            );
            if (*symbol).external_url.size() > 0 {
                {
                    rt::temp!(t, String16);
                    DebugSymbols::set_external_url(protocol_debug_symbol.arrow(), {
                        String16::construct_with_characters_str(
                            t.p(),
                            (*symbol).external_url.data(),
                            (*symbol).external_url.size(),
                        );
                        t.live()
                    });
                }
            }
            VectorDebugSymbolsUniquePtrAllocator::emplace_back_13::<*mut UniquePtrDebugSymbols>(
                (*debug_symbols).arrow(),
                &raw mut protocol_debug_symbol,
            );
        }
        i += 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredMakeWeakScope {
    pub script: *mut V8DebuggerScript,
}

impl DeferredMakeWeakScope {
    #[inline]
    pub unsafe fn new(script: *mut V8DebuggerScript) -> Self { Self { script } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { V8DebuggerScript::make_weak((*this).script); }
}

impl rt::Destroy for DeferredMakeWeakScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeferredMakeWeakScope) { DeferredMakeWeakScope::destroy(this) }
}

impl V8DebuggerAgentImpl {
    pub unsafe fn did_parse_source(this: *mut Self, mut script: UniquePtrV8DebuggerScript) {
        let _script = rt::guard(&raw mut script);
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        if V8DebuggerScript::had_compile_error(script.arrow()) {
            rt::object!(
                String16,
                script_source = V8DebuggerScript::source(script.arrow(), 0, (2147483647u32 * 2 + 1) as usize)
            );
            {
                rt::temp!(t, String16);
                V8DebuggerScript::set_source_url(script.arrow(), {
                    find_source_url(t.p(), script_source, false);
                    t.live()
                });
            }
            {
                rt::temp!(t, String16);
                V8DebuggerScript::set_source_mapping_url(script.arrow(), {
                    find_source_map_url(t.p(), script_source, false);
                    t.live()
                });
            }
            {
                rt::temp!(t, String16);
                V8DebuggerScript::set_build_id(script.arrow(), {
                    find_debug_id(t.p(), script_source, false);
                    t.live()
                });
            }
        }
        let context_id = V8DebuggerScript::execution_context_id(script.arrow());
        let context_group_id = V8InspectorImpl::context_group_id_i32((*this).m_inspector, context_id);
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected = V8InspectorImpl::get_context_with_context_id((*this).m_inspector, context_group_id, context_id)
        );
        rt::scoped!(UniquePtrDictionaryValue, execution_context_aux_data = UniquePtrDictionaryValue::new());
        if inspected.to_bool() {
            // Script reused between different groups/sessions can have a stale
            // execution context id.
            let mut aux = rt::room!(String16);
            InspectedContext::aux_data(&raw mut aux, inspected.arrow());
            let _aux = rt::guard(&raw mut aux);
            rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
            convert_json_to_cbor_u16(
                span::<u16, *const u16>::with_first(
                    String16::characters16(&raw const aux),
                    String16::length(&raw const aux),
                ),
                &raw mut cbor,
            );
            UniquePtrDictionaryValue::assign_move::<(), ()>(
                &raw mut execution_context_aux_data,
                &mut rt::scoped(DictionaryValue::cast_unique_ptr(Protocol::Value::parse_binary(
                    VectorWasmType::data(&raw mut cbor),
                    VectorWasmType::size(&raw const cbor),
                )))
                .0,
            );
        }
        let mut has_source_url_comment = V8DebuggerScript::has_source_url_comment(script.arrow());
        let mut is_module = V8DebuggerScript::is_module(script.arrow());
        rt::object!(script_id = String16::construct_copy(V8DebuggerScript::script_id(script.arrow())));
        rt::object!(script_url = String16::construct_copy(V8DebuggerScript::source_url(script.arrow())));
        rt::object!(embedder_name = String16::construct_copy(V8DebuggerScript::embedder_name(script.arrow())));
        rt::object!(String16, script_language = get_script_language(script.deref()));
        let mut code_offset = optional::<i32>::new_2();
        rt::scoped!(UniquePtrDebugSymbolsUniquePtrVector, debug_symbols = UniquePtrDebugSymbolsUniquePtrVector::new());
        if matches!(V8DebuggerScript::get_language(script.arrow()), V8DebuggerScriptLanguage::WebAssembly) {
            code_offset = optional::<i32>::from_v(V8DebuggerScript::code_offset(script.arrow()));
            get_debug_symbols(script.deref(), &raw mut debug_symbols);
        }
        <shared_ptr<V8DebuggerScript>>::assign_unique_ptr::<UniquePtrV8DebuggerScript, default_delete<V8DebuggerScript>>(
            UnorderedMapV8DebuggerScript::index(&raw mut (*this).m_scripts, script_id),
            &raw mut script,
        );
        let script_iterator = UnorderedMapV8DebuggerScript::find(&raw mut (*this).m_scripts, script_id);
        let script_ref = (*script_iterator.arrow()).second.get();
        // Release the strong reference once we exit 'didParseSource', to get notified
        // when debugger is the only one that holds the script. Has to be done after
        // script was added to m_scripts.
        let _weak_scope = rt::scoped(DeferredMakeWeakScope::new(script_ref));
        // V8 could create functions for parsed scripts before reporting and asks
        // inspector about blackboxed state, we should reset state each time when we
        // make any change that change isFunctionBlackboxed output - adding parsed
        // script is changing.
        V8DebuggerScript::reset_blackboxed_state_cache(script_ref);
        rt::object!(
            source_map_url_param = optional_2::<String16, OptionalMoveBaseString16>::construct_from_v_3(
                V8DebuggerScript::source_mapping_url(script_ref)
            )
        );
        let has_source_url_param =
            if has_source_url_comment { &raw mut has_source_url_comment } else { std::ptr::null_mut::<bool>() }
                as *const bool;
        let is_module_param = if is_module { &raw mut is_module } else { std::ptr::null_mut::<bool>() } as *const bool;
        rt::scoped!(
            UniquePtrV8StackTraceImpl,
            stack = V8StackTraceImpl::capture(V8InspectorImpl::debugger((*this).m_inspector), 1)
        );
        rt::scoped!(
            UniquePtrStackTrace_2,
            stack_trace = if stack.to_bool()
                && !{
                    let object = stack.arrow() as *const V8StackTraceImpl;
                    V8StackTraceImpl::is_empty(object)
                } {
                V8StackTraceImpl::build_inspector_object_impl_with_max_async_depth(stack.arrow(), (*this).m_debugger, 0)
            } else {
                UniquePtrStackTrace_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            }
        );
        if V8DebuggerScript::had_compile_error(script_ref) {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, optional_2<String16, OptionalMoveBaseString16>);
                rt::temp!(t_3, optional_2<String16, OptionalMoveBaseString16>);
                rt::temp!(t_4, optional_2<String16, OptionalMoveBaseString16>);
                Frontend::script_failed_to_parse(
                    &raw mut (*this).m_frontend,
                    script_id,
                    script_url,
                    V8DebuggerScript::start_line(script_ref),
                    V8DebuggerScript::start_column(script_ref),
                    V8DebuggerScript::end_line(script_ref),
                    V8DebuggerScript::end_column(script_ref),
                    context_id,
                    V8DebuggerScript::hash(script_ref),
                    {
                        V8DebuggerScript::build_id(t.p(), script_ref);
                        t.live()
                    },
                    UniquePtrDictionaryValue::new_move(&raw mut execution_context_aux_data),
                    {
                        optional_2::<String16, OptionalMoveBaseString16>::construct_move_optional_move(
                            t_2.p(),
                            source_map_url_param,
                        );
                        t_2.live()
                    },
                    optional::<bool>::from_v_bool_ptr_ref(has_source_url_param),
                    optional::<bool>::from_v_bool_ptr_ref(is_module_param),
                    optional::<i32>::from_v(V8DebuggerScript::length(script_ref)),
                    UniquePtrStackTrace_2::new_move(&raw mut stack_trace),
                    code_offset,
                    {
                        optional_2::<String16, OptionalMoveBaseString16>::construct_from_v(t_3.p(), script_language);
                        t_3.live()
                    },
                    {
                        optional_2::<String16, OptionalMoveBaseString16>::construct_from_v_ref(t_4.p(), embedder_name);
                        t_4.live()
                    },
                );
            }
            return;
        }
        let breakpoint_hints: *mut DictionaryValue = {
            rt::temp!(t, String16);
            DictionaryValue::get_object((*this).m_state, {
                String16::construct_from_str(t.p(), BREAKPOINT_HINTS.p() as *const i8);
                t.live()
            })
        };
        rt::object!(resolved_breakpoints = MapLocation::construct());
        let mut begin = MapBreakpointInfo::begin(&raw mut (*this).m_url_breakpoints);
        let end = MapBreakpointInfo::end(&raw mut (*this).m_url_breakpoints);
        while ne::<String16, BreakpointInfo, TreeNodeBreakpointInfo>(begin, end) {
            'next: {
                let pair = __map_iterator::<TreeIteratorBreakpointInfo>::deref(&raw const begin)
                    as *const pair<String16, BreakpointInfo>;
                let breakpoint_id = &raw const (*pair).first;
                let info = &raw const (*pair).second;
                rt::object!(
                    matcher =
                        Matcher::construct((*this).m_inspector, (*info).breakpoint_type, &raw const (*info).selector)
                );
                if !Matcher::matches(matcher, script_ref) {
                    break 'next;
                }
                let mut line_number = (*info).line_number;
                let mut column_number = optional::<i32>::value_or(&raw const (*info).column_number, &mut 0);
                let hint: *mut DictionaryValue = if !breakpoint_hints.is_null() {
                    DictionaryValue::get_object(breakpoint_hints, breakpoint_id)
                } else {
                    std::ptr::null_mut::<DictionaryValue>()
                };
                if !hint.is_null() {
                    adjust_breakpoint_location(script_ref, hint, &raw mut line_number, &raw mut column_number);
                }
                rt::scoped!(
                    UniquePtrLocation,
                    location = Self::set_breakpoint_impl_string16(
                        this,
                        breakpoint_id,
                        script_id,
                        &raw const (*info).condition,
                        line_number,
                        column_number
                    )
                );
                if location.to_bool() {
                    MapLocation::emplace::<
                        *const String16,
                        *mut UniquePtrLocation,
                        TreeNodeLocation,
                        *const String16,
                        UniquePtrLocation,
                        MapValueCompareLocationVoid,
                        LazySynthThreeWayComparatorLocation,
                        UniquePtrString16ValueTypeTreeNodeLocation,
                    >(resolved_breakpoints, breakpoint_id, &raw mut location);
                }
            }
            __map_iterator::<TreeIteratorBreakpointInfo>::inc(&raw mut begin);
        }
        rt::scoped!(
            UniquePtrResolvedBreakpointUniquePtrVector,
            resolved_breakpoint_objects = if !MapLocation::empty(resolved_breakpoints) {
                make_unique::<VectorResolvedBreakpoint>(VectorResolvedBreakpoint::new())
            } else {
                UniquePtrResolvedBreakpointUniquePtrVector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            }
        );
        let mut begin_2 = MapLocation::begin(resolved_breakpoints);
        let end_2 = MapLocation::end(resolved_breakpoints);
        while ne::<String16, UniquePtrLocation, TreeNodeLocation>(begin_2, end_2) {
            let pair = __map_iterator::<TreeIteratorLocation>::deref(&raw const begin_2)
                as *const pair<String16, UniquePtrLocation>;
            VectorResolvedBreakpoint::emplace_back_13::<*mut UniquePtrResolvedBreakpoint>(
                resolved_breakpoint_objects.arrow(),
                &mut rt::scoped(ResolvedBreakpointBuilder::<6>::build(ResolvedBreakpointBuilder::<2>::set_location(
                    ResolvedBreakpointBuilder::<0>::set_breakpoint_id(
                        &mut rt::scoped(ResolvedBreakpoint::create()).0,
                        &raw const (*pair).first,
                    ),
                    ProtocolObject::<Debugger::Location>::clone(
                        (*pair).second.arrow() as *const ProtocolObject<Debugger::Location>
                    ),
                )))
                .0,
            );
            __map_iterator::<TreeIteratorLocation>::inc(&raw mut begin_2);
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, optional_2<String16, OptionalMoveBaseString16>);
            rt::temp!(t_3, optional_2<String16, OptionalMoveBaseString16>);
            rt::temp!(t_4, optional_2<String16, OptionalMoveBaseString16>);
            Frontend::script_parsed(
                &raw mut (*this).m_frontend,
                script_id,
                script_url,
                V8DebuggerScript::start_line(script_ref),
                V8DebuggerScript::start_column(script_ref),
                V8DebuggerScript::end_line(script_ref),
                V8DebuggerScript::end_column(script_ref),
                context_id,
                V8DebuggerScript::hash(script_ref),
                {
                    V8DebuggerScript::build_id(t.p(), script_ref);
                    t.live()
                },
                UniquePtrDictionaryValue::new_move(&raw mut execution_context_aux_data),
                optional::<bool>::from_v(/* isLiveEdit */ false),
                {
                    optional_2::<String16, OptionalMoveBaseString16>::construct_move_optional_move(
                        t_2.p(),
                        source_map_url_param,
                    );
                    t_2.live()
                },
                optional::<bool>::from_v_bool_ptr_ref(has_source_url_param),
                optional::<bool>::from_v_bool_ptr_ref(is_module_param),
                optional::<i32>::from_v(V8DebuggerScript::length(script_ref)),
                UniquePtrStackTrace_2::new_move(&raw mut stack_trace),
                code_offset,
                {
                    optional_2::<String16, OptionalMoveBaseString16>::construct_from_v(t_3.p(), script_language);
                    t_3.live()
                },
                UniquePtrDebugSymbolsUniquePtrVector::new_move(&raw mut debug_symbols),
                {
                    optional_2::<String16, OptionalMoveBaseString16>::construct_from_v_ref(t_4.p(), embedder_name);
                    t_4.live()
                },
                UniquePtrResolvedBreakpointUniquePtrVector::new_move(&raw mut resolved_breakpoint_objects),
            );
        }
        let mut begin_3 = MapLocation::begin(resolved_breakpoints);
        let end_3 = MapLocation::end(resolved_breakpoints);
        while ne::<String16, UniquePtrLocation, TreeNodeLocation>(begin_3, end_3) {
            let pair = __map_iterator::<TreeIteratorLocation>::deref(&raw const begin_3);
            Frontend::breakpoint_resolved(
                &raw mut (*this).m_frontend,
                &raw const (*pair).first,
                UniquePtrLocation::new_move(&raw mut (*pair).second),
            );
            __map_iterator::<TreeIteratorLocation>::inc(&raw mut begin_3);
        }
        Self::set_script_instrumentation_breakpoint_if_needed(this, script_ref);
    }

    pub unsafe fn set_script_instrumentation_breakpoint_if_needed(this: *mut Self, script_ref: *mut V8DebuggerScript) {
        let breakpoints: *mut DictionaryValue = {
            rt::temp!(t, String16);
            DictionaryValue::get_object((*this).m_state, {
                String16::construct_from_str(t.p(), INSTRUMENTATION_BREAKPOINTS.p() as *const i8);
                t.live()
            })
        };
        if breakpoints.is_null() {
            return;
        }
        let is_blackboxed: bool = {
            rt::local!(t, Location);
            rt::local!(t_2, Location);
            Self::is_function_blackboxed(
                this,
                V8DebuggerScript::script_id(script_ref),
                {
                    Location::construct_with_line_number(t, 0, 0);
                    t
                },
                {
                    Location::construct_with_line_number(
                        t_2,
                        V8DebuggerScript::end_line(script_ref),
                        V8DebuggerScript::end_column(script_ref),
                    );
                    t_2
                },
            )
        };
        if is_blackboxed {
            return;
        }
        rt::object!(source_map_url = String16::construct_copy(V8DebuggerScript::source_mapping_url(script_ref)));
        rt::local!(breakpoint_id, String16);
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), *BEFORE_SCRIPT_EXECUTION.p());
            generate_instrumentation_breakpoint_id(breakpoint_id, t.live());
        }
        let _breakpoint_id = rt::guard(breakpoint_id);
        if DictionaryValue::get(breakpoints, breakpoint_id).is_null() {
            if String16::is_empty(source_map_url) {
                return;
            }
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                generate_instrumentation_breakpoint_id(t_2.p(), {
                    String16::construct_from_str(t.p(), *BEFORE_SCRIPT_WITH_SOURCE_MAP_EXECUTION.p());
                    t.live()
                });
                String16::assign_move(breakpoint_id, t_2.live());
            }
            if DictionaryValue::get(breakpoints, breakpoint_id).is_null() {
                return;
            }
        }
        let mut debugger_breakpoint_id: i32 = 0;
        if !V8DebuggerScript::set_instrumentation_breakpoint(script_ref, &raw mut debugger_breakpoint_id) {
            return;
        }
        String16::assign(
            UnorderedMapString16::index(
                &raw mut (*this).m_debugger_breakpoint_id_to_breakpoint_id,
                &raw const debugger_breakpoint_id,
            ),
            breakpoint_id,
        );
        VectorI32Allocator::push_back(
            UnorderedMapI32VectorString16::index(
                &raw mut (*this).m_breakpoint_id_to_debugger_breakpoint_ids,
                breakpoint_id,
            ),
            debugger_breakpoint_id,
        );
    }

    /// Interface for V8InspectorImpl
    pub unsafe fn did_pause_on_instrumentation(this: *mut Self, instrumentation_id: i32) {
        rt::object!(break_reason = String16::construct_from_str(*OTHER.p()));
        rt::scoped!(UniquePtrDictionaryValue, break_aux_data = UniquePtrDictionaryValue::new());
        rt::scoped!(UniquePtrCallFrameUniquePtrVector, protocol_call_frames = UniquePtrCallFrameUniquePtrVector::new());
        rt::object!(DispatchResponse, response = Self::current_call_frames(this, &raw mut protocol_call_frames));
        if !DispatchResponse::is_success(response) {
            UniquePtrCallFrameUniquePtrVector::assign_move_vector_unique_ptr_move(
                &raw mut protocol_call_frames,
                &mut rt::scoped(make_unique::<VectorCallFrame>(VectorCallFrame::new())).0,
            );
        }
        if !eq::<i32, String16>(
            UnorderedMapString16::find(
                &raw mut (*this).m_debugger_breakpoint_id_to_breakpoint_id,
                &raw const instrumentation_id,
            ),
            UnorderedMapString16::end(&raw mut (*this).m_debugger_breakpoint_id_to_breakpoint_id),
        ) {
            if !VectorCallFrame::empty(protocol_call_frames.arrow()) {
                (*this).m_instrumentation_finished = false;
                {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), *INSTRUMENTATION.p());
                    String16::assign_move(break_reason, t.live());
                }
                let mut script_id = rt::room!(String16);
                Debugger::Location::get_script_id(
                    &raw mut script_id,
                    CallFrame::get_location((*VectorCallFrame::at(protocol_call_frames.arrow(), 0)).arrow()),
                );
                let _script_id = rt::guard(&raw mut script_id);
                let script = UnorderedMapV8DebuggerScript::index(&raw mut (*this).m_scripts, &raw const script_id)
                    as *const shared_ptr<V8DebuggerScript>;
                UniquePtrDictionaryValue::assign_move::<(), ()>(
                    &raw mut break_aux_data,
                    &mut rt::scoped(DictionaryValue::create()).0,
                );
                {
                    rt::temp!(t, String16);
                    DictionaryValue::set_string(
                        break_aux_data.arrow(),
                        {
                            String16::construct_from_str(t.p(), c"scriptId".as_ptr());
                            t.live()
                        },
                        V8DebuggerScript::script_id((*script).arrow()),
                    );
                }
                {
                    rt::temp!(t, String16);
                    DictionaryValue::set_string(
                        break_aux_data.arrow(),
                        {
                            String16::construct_from_str(t.p(), c"url".as_ptr());
                            t.live()
                        },
                        V8DebuggerScript::source_url((*script).arrow()),
                    );
                }
                if !String16::is_empty(V8DebuggerScript::source_mapping_url((*script).arrow())) {
                    {
                        rt::temp!(t, String16);
                        DictionaryValue::set_string(
                            break_aux_data.arrow(),
                            {
                                String16::construct_from_str(t.p(), c"sourceMapURL".as_ptr());
                                t.live()
                            },
                            V8DebuggerScript::source_mapping_url((*script).arrow()),
                        );
                    }
                }
            }
        }
        Frontend::paused(
            &raw mut (*this).m_frontend,
            UniquePtrCallFrameUniquePtrVector::new_move(&raw mut protocol_call_frames),
            break_reason,
            UniquePtrDictionaryValue::new_move(&raw mut break_aux_data),
            make_unique::<VectorString16Allocator>(VectorString16Allocator::new()),
            Self::current_async_stack_trace(this),
            Self::current_external_stack_trace(this),
            UniquePtrStackTraceId_2::new(),
        );
    }

    pub unsafe fn did_pause(
        this: *mut Self,
        context_id: i32,
        exception: Local<Value>,
        hit_breakpoints: *const VectorI32Allocator,
        exception_type: ExceptionType,
        is_uncaught: bool,
        break_reasons: EnumSet<BreakReason>,
    ) {
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        // The step that owned the skip list and enter ranges is over. Every new step
        // command supplies its own.
        UnorderedMapI32PairVector::clear(&raw mut (*this).m_skip_list);
        UnorderedMapI32PairVector::clear(&raw mut (*this).m_enter_ranges);
        rt::scoped!(VectorString16PairAllocator, hit_reasons = VectorString16PairAllocator::new());
        if break_reasons.contains_2(BreakReason::OOM) {
            {
                let mut t: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                let mut t_2 = rt::room!(pair<*const i8, *mut rt::c_void>);
                rt::temp!(t_3, pair<String16, UniquePtrDictionaryValue>);
                pair::<String16, UniquePtrDictionaryValue>::construct_from_pair_mutrtcvoid(t_3.p(), {
                    t_2 = make_pair_str(*OOM.p(), &raw mut t);
                    &raw mut t_2
                });
                VectorString16PairAllocator::push_back_move_string16(&raw mut hit_reasons, t_3.live());
            }
        } else if break_reasons.contains_2(BreakReason::Assert) {
            {
                let mut t: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                let mut t_2 = rt::room!(pair<*const i8, *mut rt::c_void>);
                rt::temp!(t_3, pair<String16, UniquePtrDictionaryValue>);
                pair::<String16, UniquePtrDictionaryValue>::construct_from_pair_mutrtcvoid(t_3.p(), {
                    t_2 = make_pair_str(*ASSERT.p(), &raw mut t);
                    &raw mut t_2
                });
                VectorString16PairAllocator::push_back_move_string16(&raw mut hit_reasons, t_3.live());
            }
        } else if break_reasons.contains_2(BreakReason::Exception) {
            rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
            rt::scoped!(shared_ptr<InspectedContext>, inspected_context = <shared_ptr<InspectedContext>>::new());
            {
                rt::temp!(t, DispatchResponse);
                V8InspectorSessionImpl::find_injected_script(
                    t.p(),
                    (*this).m_session,
                    context_id,
                    &raw mut injected_script,
                    &raw mut inspected_context,
                );
                t.live();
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
                rt::scoped!(UniquePtrRemoteObject_2, obj = UniquePtrRemoteObject_2::new());
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, WrapOptions);
                    rt::temp!(t_3, WrapOptions);
                    rt::temp!(t_4, DispatchResponse);
                    InjectedScript::wrap_object(
                        t_4.p(),
                        injected_script.arrow(),
                        exception,
                        {
                            String16::construct_from_str(t.p(), BACKTRACE_OBJECT_GROUP.p() as *const i8);
                            t.live()
                        },
                        {
                            WrapOptions::construct_move(t_3.p(), {
                                *t_2.p() = WrapOptions {
                                    mode: WrapMode::IdOnly,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::<Object>::new(),
                                    },
                                };
                                t_2.live()
                            });
                            t_3.live()
                        },
                        &raw mut obj,
                    );
                    t_4.live();
                }
                rt::scoped!(UniquePtrDictionaryValue, break_aux_data = UniquePtrDictionaryValue::new());
                if obj.to_bool() {
                    rt::scoped!(VectorWasmType, serialized = VectorWasmType::new());
                    let object = obj.arrow() as *const RemoteObject;
                    RemoteObject::append_serialized(object, &raw mut serialized);
                    UniquePtrDictionaryValue::assign_move::<(), ()>(
                        &raw mut break_aux_data,
                        &mut rt::scoped(DictionaryValue::cast_unique_ptr(Protocol::Value::parse_binary(
                            VectorWasmType::data(&raw mut serialized),
                            VectorWasmType::size(&raw const serialized),
                        )))
                        .0,
                    );
                    {
                        rt::temp!(t, String16);
                        DictionaryValue::set_boolean(
                            break_aux_data.arrow(),
                            {
                                String16::construct_from_str(t.p(), c"uncaught".as_ptr());
                                t.live()
                            },
                            is_uncaught,
                        );
                    }
                }
                {
                    rt::temp!(t, pair<String16, UniquePtrDictionaryValue>);
                    make_pair_string16(t.p(), break_reason, &raw mut break_aux_data);
                    VectorString16PairAllocator::push_back_move_string16(&raw mut hit_reasons, t.live());
                }
            }
        }
        if break_reasons.contains_2(BreakReason::Step) || break_reasons.contains_2(BreakReason::AsyncStep) {
            {
                let mut t: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                let mut t_2 = rt::room!(pair<*const i8, *mut rt::c_void>);
                rt::temp!(t_3, pair<String16, UniquePtrDictionaryValue>);
                pair::<String16, UniquePtrDictionaryValue>::construct_from_pair_mutrtcvoid(t_3.p(), {
                    t_2 = make_pair_str(*STEP.p(), &raw mut t);
                    &raw mut t_2
                });
                VectorString16PairAllocator::push_back_move_string16(&raw mut hit_reasons, t_3.live());
            }
        }
        rt::scoped!(
            UniquePtrString16Vector,
            hit_breakpoint_ids = make_unique::<VectorString16Allocator>(VectorString16Allocator::new())
        );
        let mut hit_regular_breakpoint = false;
        for id in rt::each(
            VectorI32Allocator::begin_const(hit_breakpoints).__i,
            VectorI32Allocator::end_const(hit_breakpoints).__i,
        ) {
            let breakpoint_iterator =
                UnorderedMapString16::find(&raw mut (*this).m_debugger_breakpoint_id_to_breakpoint_id, id);
            if eq::<i32, String16>(
                breakpoint_iterator,
                UnorderedMapString16::end(&raw mut (*this).m_debugger_breakpoint_id_to_breakpoint_id),
            ) {
                continue;
            }
            let breakpoint_id = &raw const (*breakpoint_iterator.arrow()).second;
            VectorString16Allocator::emplace_back_5::<*const String16>(hit_breakpoint_ids.arrow(), breakpoint_id);
            let mut type_: BreakpointType = 0;
            let url_breakpoint = MapBreakpointInfo::find_3(&raw mut (*this).m_url_breakpoints, breakpoint_id);
            if ne::<String16, BreakpointInfo, TreeNodeBreakpointInfo>(
                url_breakpoint,
                MapBreakpointInfo::end(&raw mut (*this).m_url_breakpoints),
            ) {
                type_ = (*__map_iterator::<TreeIteratorBreakpointInfo>::arrow(&raw const url_breakpoint))
                    .second
                    .breakpoint_type;
            } else {
                parse_breakpoint_id(
                    breakpoint_id,
                    &raw mut type_,
                    std::ptr::null_mut::<String16>(),
                    std::ptr::null_mut::<i32>(),
                    std::ptr::null_mut::<i32>(),
                );
            }
            if type_ == breakpoint_type::DEBUG_COMMAND {
                {
                    let mut t: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                    let mut t_2 = rt::room!(pair<*const i8, *mut rt::c_void>);
                    rt::temp!(t_3, pair<String16, UniquePtrDictionaryValue>);
                    pair::<String16, UniquePtrDictionaryValue>::construct_from_pair_mutrtcvoid(t_3.p(), {
                        t_2 = make_pair_str(*DEBUG_COMMAND.p(), &raw mut t);
                        &raw mut t_2
                    });
                    VectorString16PairAllocator::push_back_move_string16(&raw mut hit_reasons, t_3.live());
                }
            } else {
                hit_regular_breakpoint = true;
            }
        }
        let mut i: usize = 0;
        while i < VectorString16PairAllocator::size(&raw const (*this).m_break_reason) {
            VectorString16PairAllocator::push_back_move_string16(
                &raw mut hit_reasons,
                VectorString16PairAllocator::index(&raw mut (*this).m_break_reason, i),
            );
            i += 1;
        }
        Self::clear_break_details(this);
        // Make sure that we only include (other: nullptr) once.
        rt::object!(
            other_hit_reason = pair::<String16, UniquePtrDictionaryValue>::construct_from_pair_mutrtcvoid(
                &mut make_pair_str(*OTHER.p(), &mut std::ptr::null_mut::<rt::c_void>())
            )
        );
        let other_break_reasons = hit_regular_breakpoint || hit_break_reason_encoded_as_other(break_reasons);
        if other_break_reasons
            && eq_wrap_iter::<pair<String16, UniquePtrDictionaryValue>>(
                find_ptr___wrap_iter_4::<
                    *mut pair<String16, UniquePtrDictionaryValue>,
                    pair<String16, UniquePtrDictionaryValue>,
                >(
                    VectorString16PairAllocator::begin(&raw mut hit_reasons),
                    VectorString16PairAllocator::end(&raw mut hit_reasons),
                    other_hit_reason,
                ),
                VectorString16PairAllocator::end(&raw mut hit_reasons),
            )
        {
            {
                let mut t: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                let mut t_2 = rt::room!(pair<*const i8, *mut rt::c_void>);
                rt::temp!(t_3, pair<String16, UniquePtrDictionaryValue>);
                pair::<String16, UniquePtrDictionaryValue>::construct_from_pair_mutrtcvoid(t_3.p(), {
                    t_2 = make_pair_str(*OTHER.p(), &raw mut t);
                    &raw mut t_2
                });
                VectorString16PairAllocator::push_back_move_string16(&raw mut hit_reasons, t_3.live());
            }
        }
        // We should always know why we pause: either the pause relates to this agent
        // (`hitReason` is non empty), or it relates to another agent (hit a
        // breakpoint there, or a triggered pause was scheduled by other agent).
        rt::object!(break_reason = String16::construct_from_str(*OTHER.p()));
        rt::scoped!(UniquePtrDictionaryValue, break_aux_data = UniquePtrDictionaryValue::new());
        if VectorString16PairAllocator::size(&raw const hit_reasons) == 1 {
            String16::assign(
                break_reason,
                &raw const (*VectorString16PairAllocator::index(&raw mut hit_reasons, 0)).first,
            );
            UniquePtrDictionaryValue::assign_move::<(), ()>(
                &raw mut break_aux_data,
                &raw mut (*VectorString16PairAllocator::index(&raw mut hit_reasons, 0)).second,
            );
        } else if VectorString16PairAllocator::size(&raw const hit_reasons) > 1 {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), *AMBIGUOUS.p());
                String16::assign_move(break_reason, t.live());
            }
            rt::scoped!(UniquePtrListValue, reasons = ListValue::create());
            let mut i: usize = 0;
            while i < VectorString16PairAllocator::size(&raw const hit_reasons) {
                {
                    rt::scoped!(UniquePtrDictionaryValue, reason = DictionaryValue::create());
                    {
                        rt::temp!(t, String16);
                        DictionaryValue::set_string(
                            reason.arrow(),
                            {
                                String16::construct_from_str(t.p(), c"reason".as_ptr());
                                t.live()
                            },
                            &raw const (*VectorString16PairAllocator::index(&raw mut hit_reasons, i)).first,
                        );
                    }
                    if (*VectorString16PairAllocator::index(&raw mut hit_reasons, i)).second.to_bool() {
                        {
                            rt::temp!(t, String16);
                            DictionaryValue::set_object(
                                reason.arrow(),
                                {
                                    String16::construct_from_str(t.p(), c"auxData".as_ptr());
                                    t.live()
                                },
                                UniquePtrDictionaryValue::new_move(
                                    &raw mut (*VectorString16PairAllocator::index(&raw mut hit_reasons, i)).second,
                                ),
                            );
                        }
                    }
                    ListValue::push_value(
                        reasons.arrow(),
                        UniquePtrValue::from_unique_ptr::<UniquePtrDictionaryValue, DictionaryValue>(&raw mut reason),
                    );
                }
                i += 1;
            }
            UniquePtrDictionaryValue::assign_move::<(), ()>(
                &raw mut break_aux_data,
                &mut rt::scoped(DictionaryValue::create()).0,
            );
            {
                rt::temp!(t, String16);
                DictionaryValue::set_array(
                    break_aux_data.arrow(),
                    {
                        String16::construct_from_str(t.p(), c"reasons".as_ptr());
                        t.live()
                    },
                    UniquePtrListValue::new_move(&raw mut reasons),
                );
            }
        }
        rt::scoped!(UniquePtrCallFrameUniquePtrVector, protocol_call_frames = UniquePtrCallFrameUniquePtrVector::new());
        rt::object!(DispatchResponse, response = Self::current_call_frames(this, &raw mut protocol_call_frames));
        if !DispatchResponse::is_success(response) {
            UniquePtrCallFrameUniquePtrVector::assign_move_vector_unique_ptr_move(
                &raw mut protocol_call_frames,
                &mut rt::scoped(make_unique::<VectorCallFrame>(VectorCallFrame::new())).0,
            );
        }
        Frontend::paused(
            &raw mut (*this).m_frontend,
            UniquePtrCallFrameUniquePtrVector::new_move(&raw mut protocol_call_frames),
            break_reason,
            UniquePtrDictionaryValue::new_move(&raw mut break_aux_data),
            UniquePtrString16Vector::new_move(&raw mut hit_breakpoint_ids),
            Self::current_async_stack_trace(this),
            Self::current_external_stack_trace(this),
            UniquePtrStackTraceId_2::new(),
        );
    }

    pub unsafe fn did_continue(this: *mut Self) {
        Frontend::resumed(&raw mut (*this).m_frontend);
        Frontend::flush(&raw mut (*this).m_frontend);
    }

    pub unsafe fn break_program(this: *mut Self, break_reason: *const String16, mut data: UniquePtrDictionaryValue) {
        let _data = rt::guard(&raw mut data);
        if !Self::enabled(this) || (*this).m_skip_all_pauses || !V8Debugger::can_break_program((*this).m_debugger) {
            return;
        }
        rt::scoped!(VectorString16PairAllocator, current_scheduled_reason = VectorString16PairAllocator::new());
        VectorString16PairAllocator::swap(&raw mut current_scheduled_reason, &raw mut (*this).m_break_reason);
        Self::push_break_details(this, break_reason, UniquePtrDictionaryValue::new_move(&raw mut data));
        let context_group_id = V8InspectorSessionImpl::context_group_id((*this).m_session);
        let session_id = V8InspectorSessionImpl::session_id((*this).m_session);
        let inspector = (*this).m_inspector;
        V8Debugger::break_program((*this).m_debugger, context_group_id);
        // Check that session and |this| are still around.
        if V8InspectorImpl::session_by_id(inspector, context_group_id, session_id).is_null() {
            return;
        }
        if !Self::enabled(this) {
            return;
        }
        Self::pop_break_details(this);
        VectorString16PairAllocator::swap(&raw mut (*this).m_break_reason, &raw mut current_scheduled_reason);
        if !VectorString16PairAllocator::empty(&raw const (*this).m_break_reason) {
            V8Debugger::set_pause_on_next_call(
                (*this).m_debugger,
                true,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
            );
        }
    }

    pub unsafe fn set_breakpoint_for(
        this: *mut Self,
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
        if !eq::<String16, VectorI32Allocator>(
            UnorderedMapI32VectorString16::find(
                &raw mut (*this).m_breakpoint_id_to_debugger_breakpoint_ids,
                breakpoint_id,
            ),
            UnorderedMapI32VectorString16::end(&raw mut (*this).m_breakpoint_id_to_debugger_breakpoint_ids),
        ) {
            return;
        }
        Self::set_breakpoint_impl(this, breakpoint_id, function, condition);
    }

    pub unsafe fn remove_breakpoint_for(this: *mut Self, function: Local<Function>, source: BreakpointSource) {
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
        rt::scoped!(
            VectorV8DebuggerScriptSharedPtrAllocator,
            scripts = VectorV8DebuggerScriptSharedPtrAllocator::new()
        );
        Self::remove_breakpoint_impl(this, breakpoint_id, &raw const scripts);
    }

    pub unsafe fn reset(this: *mut Self) {
        if !Self::enabled(this) {
            return;
        }
        UnorderedMapI32PairVector::clear(&raw mut (*this).m_blackboxed_positions);
        Self::reset_blackboxed_state_cache(this);
        UnorderedMapI32PairVector::clear(&raw mut (*this).m_skip_list);
        UnorderedMapI32PairVector::clear(&raw mut (*this).m_enter_ranges);
        UnorderedMapV8DebuggerScript::clear(&raw mut (*this).m_scripts);
        deque::<CachedScript>::clear::<5, 5>(&raw mut (*this).m_cached_scripts);
        (*this).m_cached_script_size = 0;
        V8Debugger::all_async_tasks_canceled((*this).m_debugger);
        UnorderedSetString16::clear(&raw mut (*this).m_blackboxed_execution_contexts);
    }

    pub unsafe fn script_collected(this: *mut Self, script: *const V8DebuggerScript) {
        rt::scoped!(VectorWasmType, bytecode = VectorWasmType::new());
        {
            rt::temp!(t, Maybe<VectorWasmType>);
            V8DebuggerScript::get_wasm_bytecode(t.p(), script, usize::MAX);
            __ignore_type::assign::<bool>(
                IGNORE_STATIC.p(),
                &Maybe::<VectorWasmType>::move_to(t.live(), &raw mut bytecode),
            );
        }
        {
            let mut cached_script = rt::room!(CachedScript);
            String16::construct_copy(&raw mut cached_script.script_id, V8DebuggerScript::script_id(script));
            V8DebuggerScript::source(&raw mut cached_script.source, script, 0, (2147483647u32 * 2 + 1) as usize);
            cached_script.bytecode = VectorWasmType::new_move(&raw mut bytecode);
            let _cached_script = rt::guard(&raw mut cached_script);
            (*this).m_cached_script_size =
                (*this).m_cached_script_size.wrapping_add(CachedScript::size(&raw const cached_script));
            deque::<CachedScript>::push_back_move_cached_script(
                &raw mut (*this).m_cached_scripts,
                &raw mut cached_script,
            );
            UnorderedMapV8DebuggerScript::erase_k(&raw mut (*this).m_scripts, V8DebuggerScript::script_id(script));
        }
        while (*this).m_cached_script_size > (*this).m_max_script_cache_size {
            let mut cached_script =
                deque::<CachedScript>::front::<5>(&raw mut (*this).m_cached_scripts) as *const CachedScript;
            (*this).m_cached_script_size = (*this).m_cached_script_size.wrapping_sub(CachedScript::size(cached_script));
            deque::<CachedScript>::pop_front_2::<5>(&raw mut (*this).m_cached_scripts);
        }
    }

    pub unsafe fn get_script_by_id(
        this: *mut Self,
        script_id: *const String16,
        p2: *const DisallowGarbageCollectionScope,
    ) -> *mut V8DebuggerScript {
        let it = UnorderedMapV8DebuggerScript::find(&raw mut (*this).m_scripts, script_id);
        if eq::<String16, shared_ptr<V8DebuggerScript>>(
            it,
            UnorderedMapV8DebuggerScript::end(&raw mut (*this).m_scripts),
        ) {
            return std::ptr::null_mut::<V8DebuggerScript>();
        }
        (*it.arrow()).second.get()
    }

    /// Validates {ranges} and converts them into a map from script id to sorted
    /// range boundaries (see isWithinOneRange) in {result}.
    pub unsafe fn process_location_ranges(
        ret: *mut DispatchResponse,
        this: *mut Self,
        ranges: *mut VectorLocationRange,
        result: *mut UnorderedMapI32PairVector,
    ) {
        rt::scoped!(UnorderedMapI32PairVector, skip_list_init = UnorderedMapI32PairVector::new());
        for range in rt::each(VectorLocationRange::begin(ranges).__i, VectorLocationRange::end(ranges).__i) {
            let start = LocationRange::get_start((*range).arrow());
            let end = LocationRange::get_end((*range).arrow());
            let mut script_id = rt::room!(String16);
            LocationRange::get_script_id(&raw mut script_id, (*range).arrow());
            let _script_id = rt::guard(&raw mut script_id);
            let it = UnorderedMapV8DebuggerScript::find(&raw mut (*this).m_scripts, &raw const script_id);
            if eq::<String16, shared_ptr<V8DebuggerScript>>(
                it,
                UnorderedMapV8DebuggerScript::end(&raw mut (*this).m_scripts),
            ) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"No script with passed id.".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            is_valid_position(ret, start);
            let _res = rt::guard(ret);
            if DispatchResponse::is_error(ret) {
                core::mem::forget(_res);
                return;
            }
            {
                rt::temp!(t, DispatchResponse);
                is_valid_position(t.p(), end);
                DispatchResponse::assign_move(ret, t.live());
            }
            if DispatchResponse::is_error(ret) {
                core::mem::forget(_res);
                return;
            }
            VectorI32PairAllocatorI32::emplace_back::<i32, i32, i32, i32>(
                UnorderedMapI32PairVector::index(&raw mut skip_list_init, &raw const script_id),
                ScriptPosition::get_line_number(start),
                ScriptPosition::get_column_number(start),
            );
            VectorI32PairAllocatorI32::emplace_back::<i32, i32, i32, i32>(
                UnorderedMapI32PairVector::index(&raw mut skip_list_init, &raw const script_id),
                ScriptPosition::get_line_number(end),
                ScriptPosition::get_column_number(end),
            );
        }
        // Verify that the skipList is sorted, and that all ranges
        // are properly defined (start comes before end).
        let mut begin = UnorderedMapI32PairVector::begin(&raw mut skip_list_init);
        let end = UnorderedMapI32PairVector::end(&raw mut skip_list_init);
        while !eq::<String16, VectorI32PairAllocatorI32>(begin, end) {
            {
                let skip_list_pair = begin.deref() as *const pair<String16, VectorI32PairAllocatorI32>;
                is_valid_range_of_positions(ret, &raw const (*skip_list_pair).second);
                let _res = rt::guard(ret);
                if DispatchResponse::is_error(ret) {
                    core::mem::forget(_res);
                    return;
                }
            }
            __hash_map_iterator::<__hash_iterator<*mut HashNodeI32PairVector>>::inc(&raw mut begin);
        }
        UnorderedMapI32PairVector::assign_move(result, &raw mut skip_list_init);
        DispatchResponse::success(ret);
    }

    pub unsafe fn stop(this: *mut Self) {
        {
            rt::temp!(t, DispatchResponse);
            Self::disable(t.p(), this);
            t.live();
        }
        (*this).m_enable_state = EnableState::Stopping;
    }
}
