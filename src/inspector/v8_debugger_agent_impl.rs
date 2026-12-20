// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger-agent-impl.cc, src/inspector/v8-debugger-agent-impl.h

use crate::gen_::src::inspector::protocol::Debugger::{
    Any, Backend, BeforeScriptExecution, BeforeScriptWithSourceMapExecution, BreakLocation,
    BreakLocation_BreakLocationBuilder_0, BreakLocation_BreakLocationBuilder_2, BreakLocation_BreakLocationBuilder_6,
    BreakLocation_TypeEnum_Call, BreakLocation_TypeEnum_DebuggerStatement, BreakLocation_TypeEnum_Return, CallFrame,
    CallFrame_CallFrameBuilder_0, CallFrame_CallFrameBuilder_126, CallFrame_CallFrameBuilder_14,
    CallFrame_CallFrameBuilder_2, CallFrame_CallFrameBuilder_30, CallFrame_CallFrameBuilder_6,
    CallFrame_CallFrameBuilder_62, DebugSymbols, DebugSymbols_DebugSymbolsBuilder_0,
    DebugSymbols_DebugSymbolsBuilder_2, DebugSymbols_TypeEnum_EmbeddedDWARF, DebugSymbols_TypeEnum_ExternalDWARF,
    DebugSymbols_TypeEnum_SourceMap, Frontend, JavaScript, LocationRange, Location_LocationBuilder_0,
    Location_LocationBuilder_2, Location_LocationBuilder_6, ReasonEnum_Ambiguous_6c9b2, ReasonEnum_Assert_f2262,
    ReasonEnum_DebugCommand_0ae99, ReasonEnum_Exception_b69c9, ReasonEnum_Instrumentation_766cc, ReasonEnum_OOM_249d2,
    ReasonEnum_Other_deda9, ReasonEnum_PromiseRejection_eb5fc, ReasonEnum_Step_011a1, ResolvedBreakpoint,
    ResolvedBreakpoint_ResolvedBreakpointBuilder_0, ResolvedBreakpoint_ResolvedBreakpointBuilder_2,
    ResolvedBreakpoint_ResolvedBreakpointBuilder_6, Scope, Scope_EmptyReasonEnum_AllUnavailable,
    Scope_EmptyReasonEnum_NoVariables, Scope_ScopeBuilder_0, Scope_ScopeBuilder_2, Scope_ScopeBuilder_6,
    Scope_TypeEnum_Block, Scope_TypeEnum_Catch, Scope_TypeEnum_Closure, Scope_TypeEnum_Eval, Scope_TypeEnum_Global,
    Scope_TypeEnum_Local, Scope_TypeEnum_Module, Scope_TypeEnum_Script, Scope_TypeEnum_WasmExpressionStack,
    Scope_TypeEnum_With, ScriptPosition, StepInto, WasmDisassemblyChunk,
    WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_0, WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_4,
    WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_6, WebAssembly,
};
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ListValue};
use crate::gen_::src::inspector::protocol::Runtime::{
    RemoteObject, RemoteObject_RemoteObjectBuilder_0, RemoteObject_RemoteObjectBuilder_2,
    RemoteObject_TypeEnum_Undefined, StackTraceId, StackTraceId_StackTraceIdBuilder_0,
    StackTraceId_StackTraceIdBuilder_2,
};
use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_inspector::{V8Inspector, V8InspectorClient_vtable, V8StackTraceId, V8URLBreakpoint};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Function, Local_String_, Local_Value, MaybeLocal_Value, v8_Local_Script_dacc5,
};
use crate::include::v8_maybe::{Maybe_i32, Maybe_vector_u8};
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_persistent_handle::Global_Object;
use crate::include::v8_primitive::String_;
use crate::include::v8_value::Value;
use crate::lib::__iterator::distance::distance_8b32;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{
    shared_ptr_InjectedScript, shared_ptr_InspectedContext, shared_ptr_V8DebuggerScript,
};
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__tuple::ignore::{__ignore_type, ignore_};
use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_3740, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, string,
};
use crate::src::base::enum_set::BreakReasons;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::{checked_cast_i32_CheckOnFailure_usize, saturated_cast_usize_9ae6};
use crate::src::base::vector::VectorOf_vector_u8_ref;
use crate::src::common::globals::kMaxInt;
use crate::src::copies::lib::__algorithm::find::find_3642;
use crate::src::copies::lib::__algorithm::find_if::{find_if_51a9, find_if_f4b9};
use crate::src::copies::lib::__algorithm::lower_bound::lower_bound_00fe;
use crate::src::copies::lib::__algorithm::upper_bound::upper_bound_b378;
use crate::src::copies::lib::__iterator::wrap_iter::{
    op_eq___wrap_iter_2cb0_ref, op_eq___wrap_iter_const_pair_i32_i32_ptr_ref, op_sub_const_pair_i32_i32_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_vector_unique_ptr_CallFrame_0_712_e3757, __Cr_unique_ptr_CallFrame_bd9ae,
    __Cr_unique_ptr_RemoteObject_46b3c, __Cr_unique_ptr_StackTraceId_8b5b0, __Cr_unique_ptr_StackTrace_d8333,
    __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100, make_unique_74e8, make_unique_DisassemblyCollectorImpl_0,
    make_unique_V8Regex_b3db, make_unique_daf0, make_unique_ee7c, make_unique_vector_String16_0,
    make_unique_vector_String16_8078, make_unique_vector_i32_0, make_unique_vector_i32_vector_i32_0,
    make_unique_vector_unique_ptr_DebugSymbols_0, make_unique_vector_unique_ptr_Location_0,
    make_unique_vector_unique_ptr_Scope_0, unique_ptr_4769, unique_ptr_CallArgument, unique_ptr_DebugSymbols,
    unique_ptr_DictionaryValue, unique_ptr_DisassemblyCollectorImpl, unique_ptr_ExceptionDetails, unique_ptr_ListValue,
    unique_ptr_Location, unique_ptr_Scope, unique_ptr_ScopeIterator, unique_ptr_V8DebuggerScript, unique_ptr_V8Regex,
    unique_ptr_Value, unique_ptr_WasmDisassemblyChunk, unique_ptr_vector_String16, unique_ptr_vector_i32,
    unique_ptr_vector_unique_ptr_BreakLocation, unique_ptr_vector_unique_ptr_DebugSymbols,
    unique_ptr_vector_unique_ptr_Location, unique_ptr_vector_unique_ptr_LocationRange,
    unique_ptr_vector_unique_ptr_Scope, unique_ptr_vector_unique_ptr_ScriptPosition,
    unique_ptr_vector_unique_ptr_SearchMatch,
};
use crate::src::copies::lib::__optional::optional::{
    __optional_storage_base_String16, optional_Binary, optional_String16, optional_bool, optional_f64,
};
use crate::src::copies::lib::__utility::pair::{
    make_pair_String16_ref_6db0, make_pair_String16_ref_a23f, make_pair_i32_i32, make_pair_i32_ref_i32_ref,
    make_pair_i8_ptr_ref_mutrtcvoid, op_eq_i32_i32_i32_i32, pair_String16_5977, pair_const_String16_011b,
    pair_const_String16_041c, pair_const_String16_BreakpointInfo, pair_const_String16_e0de, pair_const_i32_String16,
    pair_const_i8_ptr_mutrtcvoid,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_BreakLocation_10815, __Cr_vector_unique_ptr_CallFrame_38dbf, __Cr_vector_unique_ptr_SearchMatch_c7530,
    vector_DebugSymbols, vector_DisassemblyChunk, vector_String16, vector_V8URLBreakpoint, vector_b469, vector_i32,
    vector_pair_i32_i32, vector_shared_ptr_V8DebuggerScript, vector_u8, vector_unique_ptr_BreakLocation,
    vector_unique_ptr_DebugSymbols, vector_unique_ptr_Location, vector_unique_ptr_LocationRange,
    vector_unique_ptr_ResolvedBreakpoint, vector_unique_ptr_Scope, vector_unique_ptr_ScriptPosition,
    vector_unique_ptr_V8DebuggerScript,
};
use crate::src::copies::lib::deque::{deque_CachedScript, op_eq___deque_iterator_CachedScript_11ce_ref};
use crate::src::copies::lib::map::{
    __map_iterator_183c, __map_iterator_1bb1, __map_iterator_f1ee, map_String16_0b86, map_String16_BreakpointInfo,
    map_String16_unique_ptr_Location, op_eq___map_iterator_183c_ref, op_ne___map_iterator_1bb1_ref,
    op_ne___map_iterator_f1ee_ref,
};
use crate::src::copies::lib::span::{span_const_u16, span_const_u8};
use crate::src::copies::lib::unordered_map::{
    __hash_map_iterator_a046, __hash_map_iterator_b1e8, __hash_map_iterator_e671, op_eq___hash_map_iterator_8b84_ref,
    op_eq___hash_map_iterator_a046_ref, op_eq___hash_map_iterator_b1e8_ref, op_eq___hash_map_iterator_e671_ref,
    unordered_map_String16_4913, unordered_map_String16_vector_i32, unordered_map_String16_vector_pair_i32_i32,
    unordered_map_i32_String16,
};
use crate::src::copies::lib::unordered_set::unordered_set_String16;
use crate::src::debug::debug_interface::{
    BreakOnAnyException, BreakOnCaughtException, BreakOnUncaughtException, DisallowGarbageCollectionScope, Disassemble,
    DisassemblyCollector, ExceptionBreakState, ExceptionType, GetDebuggingId, NoBreakOnException, ScopeIterator,
    ScopeIterator_ScopeType, ScopeIterator_vtable, Script, SetFunctionBreakpoint, SetReturnValue, StackTraceIterator,
    WasmScript_DebugSymbols, WasmScript_DebugSymbols_Type, break_reason, kException, kPromiseRejection,
    scope_iterator_variable_info, wasm_script_debug_symbols_type,
};
use crate::src::debug::debug_stack_trace_iterator::DebugStackTraceIterator;
use crate::src::debug::interface_types::{
    BreakLocationType, Location, kCallBreakLocation, kCommonBreakLocation, kDebuggerStatementBreakLocation,
    kReturnBreakLocation,
};
use crate::src::inspector::crc32::computeCrc32;
use crate::src::inspector::injected_script::{
    InjectedScript, InjectedScript_CallFrameScope, InjectedScript_ContextScope, InjectedScript_ObjectScope,
    InjectedScript_Scope,
};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::remote_object_id::RemoteCallFrameId;
use crate::src::inspector::search_util::{findDebugId, findSourceMapURL, findSourceURL, searchInTextByLinesImpl};
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::src::inspector::string_util::{
    Binary, stackTraceIdToString, toProtocolString, toProtocolStringWithTypeCheck, toString16, toV8String,
};
use crate::src::inspector::v8_debugger::{V8Debugger, WrapOptions, WrapSerializationOptions, wrap_mode};
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_debugger_script::{V8DebuggerScript, v8_debugger_script_language};
use crate::src::inspector::v8_inspector_impl::{V8InspectorImpl, V8InspectorImpl_EvaluateScope};
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_regex::V8Regex;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, V8StackTraceImpl};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::json::ConvertJSONToCBOR_span_const_u16;
use crate::third_party::inspector_protocol::crdtp::protocol_core::ProtocolObject_Location;

pub static pauseOnExceptionsState: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"pauseOnExceptionsState"));

pub static asyncCallStackDepth_: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"asyncCallStackDepth"));

pub static blackboxPattern_: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"blackboxPattern"));

pub static skipAnonymousScripts: rt::Const<[i8; 21]> = rt::Const::new(rt::chars(b"skipAnonymousScripts"));

pub static debuggerEnabled: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"debuggerEnabled"));

pub static breakpointsActiveWhenEnabled: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"breakpointsActive"));

pub static skipAllPauses: rt::Const<[i8; 14]> = rt::Const::new(rt::chars(b"skipAllPauses"));

pub static breakpointHints_: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"breakpointHints"));

pub static breakpointHintText: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"text"));

pub static breakpointHintPrefixHash: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"prefixHash"));

pub static breakpointHintPrefixLength: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"prefixLen"));

pub static instrumentationBreakpoints: rt::Const<[i8; 27]> = rt::Const::new(rt::chars(b"instrumentationBreakpoints"));

pub static maxScriptCacheSize_: rt::Const<[i8; 19]> = rt::Const::new(rt::chars(b"maxScriptCacheSize"));

pub static kBacktraceObjectGroup: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"backtrace"));

pub static kDebuggerNotEnabled: rt::Const<[i8; 30]> = rt::Const::new(rt::chars(b"Debugger agent is not enabled"));

pub static kDebuggerNotPaused: rt::Const<[i8; 41]> =
    rt::Const::new(rt::chars(b"Can only perform operation while paused."));

pub const kBreakpointHintMaxLength: usize = 128;

pub const kBreakpointHintMaxSearchOffset: isize = 80 * 10;

// Limit the number of breakpoints returned, as we otherwise may exceed
// the maximum length of a message in mojo (see https://crbug.com/1105172).
pub const kMaxNumBreakpoints: usize = 1000;

// TODO(1099680): getScriptSource and getWasmBytecode return Wasm wire bytes
// as protocol::Binary, which is encoded as JSON string in the communication
// to the DevTools front-end and hence leads to either crashing the renderer
// that is being debugged or the renderer that's running the front-end if we
// allow arbitrarily big Wasm byte sequences here. Ideally we would find a
// different way to transfer the wire bytes (middle- to long-term), but as a
// short-term solution, we should at least not crash.
pub const kWasmBytecodeMaxLength: usize = (String_::kMaxLength / 4 * 3) as usize;

pub static kWasmBytecodeExceedsTransferLimit: rt::Const<[i8; 48]> =
    rt::Const::new(rt::chars(b"WebAssembly bytecode exceeds the transfer limit"));

pub unsafe fn generateBreakpointId_String16_ref(
    ret: *mut String16,
    type_: BreakpointType,
    scriptSelector: *const String16,
    lineNumber: i32,
    columnNumber: i32,
) {
    let mut builder = rt::room!(String16Builder);
    String16Builder::ctor(&raw mut builder);
    let _builder = rt::guard(&raw mut builder);
    String16Builder::appendNumber(&raw mut builder, type_);
    String16Builder::append(&raw mut builder, b':' as i8);
    String16Builder::appendNumber(&raw mut builder, lineNumber);
    String16Builder::append(&raw mut builder, b':' as i8);
    String16Builder::appendNumber(&raw mut builder, columnNumber);
    String16Builder::append(&raw mut builder, b':' as i8);
    String16Builder::append_String16_ref(&raw mut builder, scriptSelector);
    String16Builder::toString(ret, &raw mut builder);
}

pub unsafe fn generateBreakpointId(ret: *mut String16, type_: BreakpointType, function: Local_Function) {
    let mut builder = rt::room!(String16Builder);
    String16Builder::ctor(&raw mut builder);
    let _builder = rt::guard(&raw mut builder);
    String16Builder::appendNumber(&raw mut builder, type_);
    String16Builder::append(&raw mut builder, b':' as i8);
    String16Builder::appendNumber(&raw mut builder, GetDebuggingId(function));
    String16Builder::toString(ret, &raw mut builder);
}

pub unsafe fn generateInstrumentationBreakpointId(ret: *mut String16, instrumentation: *const String16) {
    let mut builder = rt::room!(String16Builder);
    String16Builder::ctor(&raw mut builder);
    let _builder = rt::guard(&raw mut builder);
    String16Builder::appendNumber(&raw mut builder, breakpoint_type::kInstrumentationBreakpoint);
    String16Builder::append(&raw mut builder, b':' as i8);
    String16Builder::append_String16_ref(&raw mut builder, instrumentation);
    String16Builder::toString(ret, &raw mut builder);
}

pub unsafe fn parseBreakpointId(
    breakpointId: *const String16,
    type_: *mut BreakpointType,
    scriptSelector: *mut String16,
    lineNumber: *mut i32,
    columnNumber: *mut i32,
) -> bool {
    let typeLineSeparator = String16::find(breakpointId, b':' as u16, 0);
    if typeLineSeparator == String16::kNotFound {
        return false;
    }
    let rawType: i32 = {
        rt::temp!(t_1, String16);
        String16::substring(t_1.p(), breakpointId, 0, typeLineSeparator);
        String16::toInteger(t_1.live(), std::ptr::null_mut::<bool>())
    };
    if rawType < breakpoint_type::kByUrl || rawType > breakpoint_type::kInstrumentationBreakpoint {
        return false;
    }
    if !type_.is_null() {
        *type_ = rawType;
    }
    if rawType == breakpoint_type::kDebugCommand
        || rawType == breakpoint_type::kMonitorCommand
        || rawType == breakpoint_type::kBreakpointAtEntry
        || rawType == breakpoint_type::kInstrumentationBreakpoint
    {
        // The script and source position are not encoded in this case.
        return true;
    }
    let lineColumnSeparator = String16::find(breakpointId, b':' as u16, typeLineSeparator.wrapping_add(1));
    if lineColumnSeparator == String16::kNotFound {
        return false;
    }
    let columnSelectorSeparator = String16::find(breakpointId, b':' as u16, lineColumnSeparator.wrapping_add(1));
    if columnSelectorSeparator == String16::kNotFound {
        return false;
    }
    if !scriptSelector.is_null() {
        {
            rt::temp!(t_2, String16);
            String16::substring(
                t_2.p(),
                breakpointId,
                columnSelectorSeparator.wrapping_add(1),
                (2147483647u32 * 2 + 1) as usize,
            );
            String16::v8_inspector_op_assign_String16_ref_3cee2(scriptSelector, t_2.live())
        };
    }
    if !lineNumber.is_null() {
        {
            rt::temp!(t_3, String16);
            String16::substring(
                t_3.p(),
                breakpointId,
                typeLineSeparator.wrapping_add(1),
                lineColumnSeparator.wrapping_sub(typeLineSeparator).wrapping_sub(1),
            );
            *lineNumber = String16::toInteger(t_3.live(), std::ptr::null_mut::<bool>());
        }
    }
    if !columnNumber.is_null() {
        {
            rt::temp!(t_4, String16);
            String16::substring(
                t_4.p(),
                breakpointId,
                lineColumnSeparator.wrapping_add(1),
                columnSelectorSeparator.wrapping_sub(lineColumnSeparator).wrapping_sub(1),
            );
            *columnNumber = String16::toInteger(t_4.live(), std::ptr::null_mut::<bool>());
        }
    }
    true
}

pub unsafe fn positionComparator(a: pair_i32_i32, b: pair_i32_i32) -> bool {
    if a.first != b.first {
        return a.first < b.first;
    }
    a.second < b.second
}

pub unsafe fn positionComparator_plain(p0: *const pair_i32_i32, p1: *const pair_i32_i32) -> bool {
    positionComparator(*p0, *p1)
}

// {ranges} is a sorted list of [start, end) pairs, flattened into a single
// vector: [ranges[0], ranges[1]), [ranges[2], ranges[3]), ... A trailing
// start without an end extends to the end of the script.
// Returns true, iff [start, end) lies within a single range of {ranges}.
pub unsafe fn isWithinOneRange(
    ranges: *const vector_pair_i32_i32,
    start: *const Location,
    end: *const Location,
) -> bool {
    // The first boundary strictly after {start}. Its index is odd iff {start}
    // lies within [ranges[2k], ranges[2k+1]).
    let itStartRange = upper_bound_b378(
        vector_pair_i32_i32::begin_const(ranges),
        vector_pair_i32_i32::end_const(ranges),
        &make_pair_i32_i32(Location::GetLineNumber(start), Location::GetColumnNumber(start)),
        Some(positionComparator_plain),
    );
    let itEndRange = lower_bound_00fe(
        itStartRange,
        vector_pair_i32_i32::end_const(ranges),
        &make_pair_i32_i32(Location::GetLineNumber(end), Location::GetColumnNumber(end)),
        Some(positionComparator_plain),
    );
    op_eq___wrap_iter_const_pair_i32_i32_ptr_ref(itStartRange, itEndRange)
        && distance_8b32(vector_pair_i32_i32::begin_const(ranges), itStartRange) % 2 != 0
}

pub unsafe fn breakpointHint(
    script: *const V8DebuggerScript,
    breakpointLineNumber: i32,
    breakpointColumnNumber: i32,
    actualLineNumber: i32,
    actualColumnNumber: i32,
) -> unique_ptr_DictionaryValue {
    let mut actualOffset: i32 = 0;
    let mut breakpointOffset: i32 = 0;
    if !Maybe_i32::To(&V8DebuggerScript::offset(script, actualLineNumber, actualColumnNumber), &raw mut actualOffset)
        || !Maybe_i32::To(
            &V8DebuggerScript::offset(script, breakpointLineNumber, breakpointColumnNumber),
            &raw mut breakpointOffset,
        )
    {
        return unique_ptr_DictionaryValue::new_default_delete_DictionaryValue_0();
    }
    let mut hintObject = DictionaryValue::create();
    let _hintObject = rt::guard(&raw mut hintObject);
    let mut rawHint = rt::room!(String16);
    V8DebuggerScript::source(&raw mut rawHint, script, actualOffset as usize, kBreakpointHintMaxLength);
    let _rawHint = rt::guard(&raw mut rawHint);
    let offsetAndLength = String16::getTrimmedOffsetAndLength(&raw const rawHint);
    let mut hint = rt::room!(String16);
    String16::substring(&raw mut hint, &raw const rawHint, offsetAndLength.first, offsetAndLength.second);
    let _hint = rt::guard(&raw mut hint);
    let mut i: usize = 0;
    while i < String16::length(&raw const hint) {
        if String16::op_index(&raw const hint, i) == 13
            || String16::op_index(&raw const hint, i) == b'\n' as u16
            || String16::op_index(&raw const hint, i) == b';' as u16
        {
            {
                rt::temp!(t_1, String16);
                String16::substring(t_1.p(), &raw const hint, 0, i);
                String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut hint, t_1.live())
            };
            break;
        }
        i = i.wrapping_add(1);
    }
    {
        rt::temp!(t_2, String16);
        DictionaryValue::setString(
            hintObject.op_arrow(),
            {
                String16::ctor_i8_ptr(t_2.p(), breakpointHintText.p() as *const i8);
                t_2.live()
            },
            &raw const hint,
        );
    }
    // Also store the hash of the text between the requested breakpoint location
    // and the actual breakpoint location. If we see the same prefix text next
    // time, we will keep the breakpoint at the same location (so that
    // breakpoints do not slide around on reloads without any edits).
    if breakpointOffset <= actualOffset {
        let length: usize = (actualOffset.wrapping_sub(breakpointOffset) as usize).wrapping_add(offsetAndLength.first);
        let mut prefix = rt::room!(String16);
        V8DebuggerScript::source(&raw mut prefix, script, breakpointOffset as usize, length);
        let _prefix = rt::guard(&raw mut prefix);
        let crc32 = computeCrc32(&raw const prefix);
        {
            rt::temp!(t_3, String16);
            DictionaryValue::setInteger(
                hintObject.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_3.p(), breakpointHintPrefixHash.p() as *const i8);
                    t_3.live()
                },
                crc32,
            );
        }
        {
            rt::temp!(t_4, String16);
            DictionaryValue::setInteger(
                hintObject.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_4.p(), breakpointHintPrefixLength.p() as *const i8);
                    t_4.live()
                },
                checked_cast_i32_CheckOnFailure_usize(length),
            );
        }
    }
    _hintObject.forget();
    hintObject
}

pub unsafe fn adjustBreakpointLocation(
    script: *const V8DebuggerScript,
    hintObject: *const DictionaryValue,
    lineNumber: *mut i32,
    columnNumber: *mut i32,
) {
    if *lineNumber < V8DebuggerScript::startLine(script) || *lineNumber > V8DebuggerScript::endLine(script) {
        return;
    }
    if *lineNumber == V8DebuggerScript::startLine(script) && *columnNumber < V8DebuggerScript::startColumn(script) {
        return;
    }
    if *lineNumber == V8DebuggerScript::endLine(script) && V8DebuggerScript::endColumn(script) < *columnNumber {
        return;
    }
    let mut sourceOffset: i32 = 0;
    if !Maybe_i32::To(&V8DebuggerScript::offset(script, *lineNumber, *columnNumber), &raw mut sourceOffset) {
        return;
    }
    let mut prefixLength: i32 = 0;
    {
        rt::temp!(t_1, String16);
        String16::ctor_i8_ptr(t_1.p(), breakpointHintPrefixLength.p() as *const i8);
        DictionaryValue::getInteger(hintObject, t_1.live(), &raw mut prefixLength)
    };
    let mut hint = rt::room!(String16);
    String16::ctor(&raw mut hint);
    let _hint = rt::guard(&raw mut hint);
    if {
        rt::temp!(t_2, String16);
        String16::ctor_i8_ptr(t_2.p(), breakpointHintText.p() as *const i8);
        !DictionaryValue::getString(hintObject, t_2.live(), &raw mut hint) || String16::isEmpty(&raw const hint)
    } {
        return;
    }
    let searchRegionOffset: isize = (sourceOffset as isize).wrapping_sub(kBreakpointHintMaxSearchOffset).max(0);
    let offset = (sourceOffset as isize).wrapping_sub(searchRegionOffset) as usize;
    let searchRegionSize: usize = offset.wrapping_add(
        kBreakpointHintMaxSearchOffset
            .max((prefixLength as usize).wrapping_add(String16::length(&raw const hint)) as isize) as usize,
    );
    let mut searchArea = rt::room!(String16);
    V8DebuggerScript::source(&raw mut searchArea, script, searchRegionOffset as usize, searchRegionSize);
    let _searchArea = rt::guard(&raw mut searchArea);
    // Let us see if the breakpoint hint text appears at the same location
    // as before, with the same prefix text in between. If yes, then we just use
    // that position.
    let mut prefixHash: i32 = 0;
    if {
        rt::temp!(t_3, String16);
        rt::temp!(t_4, String16);
        rt::temp!(t_5, String16);
        String16::ctor_i8_ptr(t_3.p(), breakpointHintPrefixHash.p() as *const i8);
        DictionaryValue::getInteger(hintObject, t_3.live(), &raw mut prefixHash)
            && offset.wrapping_add(prefixLength as usize).wrapping_add(String16::length(&raw const hint))
                <= String16::length(&raw const searchArea)
            && String16::op_eq(
                {
                    String16::substring(
                        t_4.p(),
                        &raw const searchArea,
                        offset.wrapping_add(prefixLength as usize),
                        String16::length(&raw const hint),
                    );
                    t_4.live()
                },
                &raw const hint,
            )
            && computeCrc32({
                String16::substring(t_5.p(), &raw const searchArea, offset, prefixLength as usize);
                t_5.live()
            }) == prefixHash
    } {
        let hintPosition = V8DebuggerScript::location(
            script,
            (searchRegionOffset as i32).wrapping_add(offset as i32).wrapping_add(prefixLength),
        );
        *lineNumber = Location::GetLineNumber(&raw const hintPosition);
        *columnNumber = Location::GetColumnNumber(&raw const hintPosition);
        return;
    }
    let nextMatch = String16::find_String16_ref(&raw const searchArea, &raw const hint, offset);
    let prevMatch = String16::reverseFind(&raw const searchArea, &raw const hint, offset);
    if nextMatch == String16::kNotFound && prevMatch == String16::kNotFound {
        return;
    }
    let mut bestMatch: usize = 0;
    if nextMatch == String16::kNotFound || nextMatch > offset.wrapping_add(kBreakpointHintMaxSearchOffset as usize) {
        bestMatch = prevMatch;
    } else if prevMatch == String16::kNotFound {
        bestMatch = nextMatch;
    } else {
        bestMatch = if nextMatch.wrapping_sub(offset) < offset.wrapping_sub(prevMatch) { nextMatch } else { prevMatch };
    }
    bestMatch = bestMatch.wrapping_add(searchRegionOffset as usize);
    let hintPosition = V8DebuggerScript::location(script, bestMatch as i32);
    if Location::IsEmpty(&raw const hintPosition) {
        return;
    }
    *lineNumber = Location::GetLineNumber(&raw const hintPosition);
    *columnNumber = Location::GetColumnNumber(&raw const hintPosition);
}

pub unsafe fn breakLocationType(ret: *mut String16, type_: BreakLocationType) {
    match type_ {
        kCallBreakLocation => {
            String16::ctor_i8_ptr(ret, *BreakLocation_TypeEnum_Call.p());
            return;
        }
        kReturnBreakLocation => {
            String16::ctor_i8_ptr(ret, *BreakLocation_TypeEnum_Return.p());
            return;
        }
        kDebuggerStatementBreakLocation => {
            String16::ctor_i8_ptr(ret, *BreakLocation_TypeEnum_DebuggerStatement.p());
            return;
        }
        kCommonBreakLocation => {
            String16::ctor(ret);
            return;
        }
        _ => {}
    }
    String16::ctor(ret);
}

pub unsafe fn scopeType(ret: *mut String16, type_: ScopeIterator_ScopeType) {
    match type_ {
        ScopeIterator::ScopeTypeGlobal => {
            String16::ctor_i8_ptr(ret, *Scope_TypeEnum_Global.p());
            return;
        }
        ScopeIterator::ScopeTypeLocal => {
            String16::ctor_i8_ptr(ret, *Scope_TypeEnum_Local.p());
            return;
        }
        ScopeIterator::ScopeTypeWith => {
            String16::ctor_i8_ptr(ret, *Scope_TypeEnum_With.p());
            return;
        }
        ScopeIterator::ScopeTypeClosure => {
            String16::ctor_i8_ptr(ret, *Scope_TypeEnum_Closure.p());
            return;
        }
        ScopeIterator::ScopeTypeCatch => {
            String16::ctor_i8_ptr(ret, *Scope_TypeEnum_Catch.p());
            return;
        }
        ScopeIterator::ScopeTypeBlock => {
            String16::ctor_i8_ptr(ret, *Scope_TypeEnum_Block.p());
            return;
        }
        ScopeIterator::ScopeTypeScript => {
            String16::ctor_i8_ptr(ret, *Scope_TypeEnum_Script.p());
            return;
        }
        ScopeIterator::ScopeTypeEval => {
            String16::ctor_i8_ptr(ret, *Scope_TypeEnum_Eval.p());
            return;
        }
        ScopeIterator::ScopeTypeModule => {
            String16::ctor_i8_ptr(ret, *Scope_TypeEnum_Module.p());
            return;
        }
        ScopeIterator::ScopeTypeWasmExpressionStack => {
            String16::ctor_i8_ptr(ret, *Scope_TypeEnum_WasmExpressionStack.p());
            return;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn buildScopes(
    ret: *mut DispatchResponse,
    isolate: *mut Isolate,
    iterator: *mut ScopeIterator,
    injectedScript: *mut InjectedScript,
    scopes: *mut unique_ptr_vector_unique_ptr_Scope,
) {
    unique_ptr_vector_unique_ptr_Scope::op_assign(scopes, &mut rt::scoped(make_unique_vector_unique_ptr_Scope_0()).0);
    if injectedScript.is_null() {
        DispatchResponse::Success(ret);
        return;
    }
    if ((**(iterator as *const *const ScopeIterator_vtable)).Done)(iterator) {
        DispatchResponse::Success(ret);
        return;
    }
    while !((**(iterator as *const *const ScopeIterator_vtable)).Done)(iterator) {
        {
            let mut object = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0();
            let _object = rt::guard(&raw mut object);
            {
                rt::temp!(t_1, String16);
                rt::temp!(t_3, WrapOptions);
                rt::temp!(t_2, WrapOptions);
                InjectedScript::wrapObject(
                    ret,
                    injectedScript,
                    Local_Value::new_Object(((**(iterator as *const *const ScopeIterator_vtable)).GetObject)(iterator)),
                    {
                        String16::ctor_i8_ptr(t_1.p(), kBacktraceObjectGroup.p() as *const i8);
                        t_1.live()
                    },
                    {
                        WrapOptions::ctor(t_2.p(), {
                            *t_3.p() = WrapOptions {
                                mode: wrap_mode::kIdOnly,
                                serializationOptions: WrapSerializationOptions {
                                    maxDepth: kMaxInt,
                                    additionalParameters: Global_Object::new(),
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
            if !DispatchResponse::IsSuccess(ret) {
                _result.forget();
                return;
            }
            let mut scope: unique_ptr_Scope = {
                rt::temp!(t_5, Scope_ScopeBuilder_0);
                rt::temp!(t_4, String16);
                *t_5.p() = Scope::create();
                Scope_ScopeBuilder_6::build(Scope_ScopeBuilder_2::setObject(
                    Scope_ScopeBuilder_0::setType(t_5.live(), {
                        scopeType(t_4.p(), ((**(iterator as *const *const ScopeIterator_vtable)).GetType)(iterator));
                        t_4.live()
                    }),
                    __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut object),
                ))
            };
            let _scope = rt::guard(&raw mut scope);
            let mut name = rt::room!(String16);
            toProtocolStringWithTypeCheck(
                &raw mut name,
                isolate,
                ((**(iterator as *const *const ScopeIterator_vtable)).GetFunctionDebugName)(iterator),
            );
            let _name = rt::guard(&raw mut name);
            if !String16::isEmpty(&raw const name) {
                Scope::setName(scope.op_arrow(), &raw const name);
            }
            if ((**(iterator as *const *const ScopeIterator_vtable)).HasLocationInfo)(iterator) {
                let mut scriptId = rt::room!(String16);
                String16::fromInteger(
                    &raw mut scriptId,
                    ((**(iterator as *const *const ScopeIterator_vtable)).GetScriptId)(iterator),
                );
                let _scriptId = rt::guard(&raw mut scriptId);
                let start: Location = ((**(iterator as *const *const ScopeIterator_vtable)).GetStartLocation)(iterator);
                Scope::setStartLocation(
                    scope.op_arrow(),
                    Location_LocationBuilder_6::build(Location_LocationBuilder_6::setColumnNumber(
                        Location_LocationBuilder_2::setLineNumber(
                            Location_LocationBuilder_0::setScriptId(
                                &mut rt::scoped(crate::gen_::src::inspector::protocol::Debugger::Location::create()).0,
                                &raw const scriptId,
                            ),
                            Location::GetLineNumber(&raw const start),
                        ),
                        Location::GetColumnNumber(&raw const start),
                    )),
                );
                let end: Location = ((**(iterator as *const *const ScopeIterator_vtable)).GetEndLocation)(iterator);
                Scope::setEndLocation(
                    scope.op_arrow(),
                    Location_LocationBuilder_6::build(Location_LocationBuilder_6::setColumnNumber(
                        Location_LocationBuilder_2::setLineNumber(
                            Location_LocationBuilder_0::setScriptId(
                                &mut rt::scoped(crate::gen_::src::inspector::protocol::Debugger::Location::create()).0,
                                &raw const scriptId,
                            ),
                            Location::GetLineNumber(&raw const end),
                        ),
                        Location::GetColumnNumber(&raw const end),
                    )),
                );
            }
            match ((**(iterator as *const *const ScopeIterator_vtable)).GetVariableInfo)(iterator) {
                scope_iterator_variable_info::kEmpty => {
                    rt::temp!(t_6, String16);
                    Scope::setEmptyReason(scope.op_arrow(), {
                        String16::ctor_i8_ptr(t_6.p(), *Scope_EmptyReasonEnum_NoVariables.p());
                        t_6.live()
                    });
                }
                scope_iterator_variable_info::kAllUnavailable => {
                    rt::temp!(t_7, String16);
                    Scope::setEmptyReason(scope.op_arrow(), {
                        String16::ctor_i8_ptr(t_7.p(), *Scope_EmptyReasonEnum_AllUnavailable.p());
                        t_7.live()
                    });
                }
                scope_iterator_variable_info::kAvailable => {}
                _ => {}
            }
            vector_unique_ptr_Scope::emplace_back_unique_ptr_Scope((*scopes).op_arrow(), &raw mut scope);
        }
        ((**(iterator as *const *const ScopeIterator_vtable)).Advance)(iterator);
    }
    DispatchResponse::Success(ret);
}

pub unsafe fn getOrCreateObject(object: *mut DictionaryValue, key: *const String16) -> *mut DictionaryValue {
    let mut value = DictionaryValue::getObject(object, key);
    if !value.is_null() {
        return value;
    }
    let mut newDictionary = DictionaryValue::create();
    let _newDictionary = rt::guard(&raw mut newDictionary);
    value = newDictionary.get();
    DictionaryValue::setObject(object, key, unique_ptr_DictionaryValue::new(&raw mut newDictionary));
    value
}

pub unsafe fn isValidPosition(ret: *mut DispatchResponse, position: *mut ScriptPosition) {
    if ScriptPosition::getLineNumber(position) < 0 {
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"Position missing 'line' or 'line' < 0.".as_ptr(), rt::zeroed!(allocator_i8));
            DispatchResponse::ServerError(ret, t_1.live());
        }
        return;
    }
    if ScriptPosition::getColumnNumber(position) < 0 {
        {
            rt::temp!(t_2, string);
            string::ctor_0(t_2.p(), c"Position missing 'column' or 'column' < 0.".as_ptr(), rt::zeroed!(allocator_i8));
            DispatchResponse::ServerError(ret, t_2.live());
        }
        return;
    }
    DispatchResponse::Success(ret);
}

pub unsafe fn isValidRangeOfPositions(ret: *mut DispatchResponse, positions: *const vector_pair_i32_i32) {
    let mut i: usize = 1;
    while i < vector_pair_i32_i32::size(positions) {
        'next: {
            if (*vector_pair_i32_i32::op_index_const(positions, i.wrapping_sub(1))).first
                < (*vector_pair_i32_i32::op_index_const(positions, i)).first
            {
                break 'next;
            }
            if (*vector_pair_i32_i32::op_index_const(positions, i.wrapping_sub(1))).first
                == (*vector_pair_i32_i32::op_index_const(positions, i)).first
                && (*vector_pair_i32_i32::op_index_const(positions, i.wrapping_sub(1))).second
                    < (*vector_pair_i32_i32::op_index_const(positions, i)).second
            {
                break 'next;
            }
            {
                rt::temp!(t_1, string);
                string::ctor_0(
                    t_1.p(),
                    c"Input positions array is not sorted or contains duplicate values.".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        i = i.wrapping_add(1);
    }
    DispatchResponse::Success(ret);
}

pub unsafe fn hitBreakReasonEncodedAsOther(breakReasons: BreakReasons) -> bool {
    // The listed break reasons are not explicitly encoded in CDP when
    // reporting the break. They are summarized as 'other'.
    let otherBreakReasons = BreakReasons { bits_: 161 };
    breakReasons.contains_any(otherBreakReasons)
}

impl V8DebuggerAgentImpl_BreakpointInfo {
    pub unsafe fn FromURLBreakpoint(ret: *mut Self, info: *const V8URLBreakpoint) {
        let mut type_: BreakpointType = breakpoint_type::kByUrl;
        match (*info).selectorType {
            V8URLBreakpoint::kUrl => {
                type_ = breakpoint_type::kByUrl;
            }
            V8URLBreakpoint::kUrlRegex => {
                type_ = breakpoint_type::kByUrlRegex;
            }
            V8URLBreakpoint::kScriptHash => {
                type_ = breakpoint_type::kByScriptHash;
            }
            _ => {}
        }
        (*ret).line_number = (*info).lineNumber;
        (*ret).column_number = (*info).columnNumber;
        (*ret).breakpoint_type = type_;
        toString16(&raw mut (*ret).selector, &raw const (*info).selector);
        toString16(&raw mut (*ret).condition, &raw const (*info).condition);
    }
}

impl V8DebuggerAgentImpl {
    pub unsafe fn ctor(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        frontendChannel: *mut FrontendChannel,
        state: *mut DictionaryValue,
        embedderBreakpoints: *mut vector_V8URLBreakpoint,
    ) {
        *(this as *mut Backend) = Backend::new();
        (*this).base.vptr = &raw const V8DebuggerAgentImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_inspector = V8InspectorSessionImpl::inspector(session);
        (*this).m_debugger = V8InspectorImpl::debugger((*this).m_inspector);
        (*this).m_session = session;
        (*this).m_enableState = Self::kDisabled;
        (*this).m_state = state;
        (*this).m_frontend = Frontend::new(frontendChannel);
        (*this).m_isolate = V8InspectorImpl::isolate((*this).m_inspector);
        (*this).m_scripts = unordered_map_String16_4913::new();
        (*this).m_breakpointIdToDebuggerBreakpointIds = unordered_map_String16_vector_i32::new();
        (*this).m_debuggerBreakpointIdToBreakpointId = unordered_map_i32_String16::new();
        map_String16_0b86::ctor(&raw mut (*this).m_wasmDisassemblies);
        (*this).m_nextWasmDisassemblyStreamId = 0;
        (*this).m_maxScriptCacheSize = 0;
        (*this).m_cachedScriptSize = 0;
        (*this).m_cachedScripts = deque_CachedScript::new();
        (*this).m_breakReason = vector_b469::new();
        (*this).m_skipAllPauses = false;
        (*this).m_skipAllPausesFromEmbedder = false;
        (*this).m_breakpointsActive = false;
        (*this).m_instrumentationFinished = true;
        (*this).m_skipAnonymousScripts = false;
        (*this).m_blackboxPattern = unique_ptr_V8Regex::new_default_delete_V8Regex_0();
        (*this).m_blackboxedPositions = unordered_map_String16_vector_pair_i32_i32::new();
        (*this).m_skipList = unordered_map_String16_vector_pair_i32_i32::new();
        (*this).m_enterRanges = unordered_map_String16_vector_pair_i32_i32::new();
        (*this).m_blackboxedExecutionContexts = unordered_set_String16::new();
        map_String16_BreakpointInfo::ctor(&raw mut (*this).m_urlBreakpoints);
        for bp in rt::each(
            vector_V8URLBreakpoint::begin(embedderBreakpoints).__i_,
            vector_V8URLBreakpoint::end(embedderBreakpoints).__i_,
        ) {
            let mut id = rt::room!(String16);
            toString16(&raw mut id, &raw const (*bp).breakpointId);
            let _id = rt::guard(&raw mut id);
            let mut info = rt::room!(V8DebuggerAgentImpl_BreakpointInfo);
            V8DebuggerAgentImpl_BreakpointInfo::FromURLBreakpoint(&raw mut info, bp);
            let _info = rt::guard(&raw mut info);
            V8DebuggerAgentImpl_BreakpointInfo::op_assign(
                map_String16_BreakpointInfo::op_index(&raw mut (*this).m_urlBreakpoints, &raw const id),
                &raw mut info,
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const V8DebuggerAgentImpl_VTABLE.0.0.slots as *const rt::Table;
        map_String16_BreakpointInfo::dtor(&raw mut (*this).m_urlBreakpoints);
        unordered_set_String16::dtor(&raw mut (*this).m_blackboxedExecutionContexts);
        unordered_map_String16_vector_pair_i32_i32::dtor(&raw mut (*this).m_enterRanges);
        unordered_map_String16_vector_pair_i32_i32::dtor(&raw mut (*this).m_skipList);
        unordered_map_String16_vector_pair_i32_i32::dtor(&raw mut (*this).m_blackboxedPositions);
        unique_ptr_V8Regex::dtor(&raw mut (*this).m_blackboxPattern);
        vector_b469::dtor(&raw mut (*this).m_breakReason);
        deque_CachedScript::dtor(&raw mut (*this).m_cachedScripts);
        map_String16_0b86::dtor(&raw mut (*this).m_wasmDisassemblies);
        unordered_map_i32_String16::dtor(&raw mut (*this).m_debuggerBreakpointIdToBreakpointId);
        unordered_map_String16_vector_i32::dtor(&raw mut (*this).m_breakpointIdToDebuggerBreakpointIds);
        unordered_map_String16_4913::dtor(&raw mut (*this).m_scripts);
        Backend::dtor(this as *mut Backend);
    }

    pub unsafe fn enableImpl(this: *mut Self) {
        (*this).m_enableState = Self::kEnabled;
        {
            rt::temp!(t_1, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), debuggerEnabled.p() as *const i8);
                    t_1.live()
                },
                true,
            );
        }
        V8Debugger::enable((*this).m_debugger);
        let mut compiledScripts = rt::room!(vector_unique_ptr_V8DebuggerScript);
        V8Debugger::getCompiledScripts(
            &raw mut compiledScripts,
            (*this).m_debugger,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
            this,
        );
        let _compiledScripts = rt::guard(&raw mut compiledScripts);
        for script in rt::each(
            vector_unique_ptr_V8DebuggerScript::begin(&raw mut compiledScripts).__i_,
            vector_unique_ptr_V8DebuggerScript::end(&raw mut compiledScripts).__i_,
        ) {
            Self::didParseSource(this, unique_ptr_V8DebuggerScript::new(script));
        }
        {
            rt::temp!(t_2, String16);
            (*this).m_breakpointsActive = DictionaryValue::booleanProperty(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_2.p(), breakpointsActiveWhenEnabled.p() as *const i8);
                    t_2.live()
                },
                true,
            );
        }
        if (*this).m_breakpointsActive {
            V8Debugger::setBreakpointsActive((*this).m_debugger, true);
        }
        if Self::isPaused(this) {
            Self::didPause(
                this,
                0,
                Local_Value::new(),
                &rt::scoped(vector_i32::new()).0,
                kException,
                false,
                BreakReasons { bits_: 1 },
            );
        }
    }

    pub unsafe fn enable(
        ret: *mut DispatchResponse,
        this: *mut Self,
        maxScriptsCacheSize: optional_f64,
        outDebuggerId: *mut String16,
    ) {
        if (*this).m_enableState as i32 == Self::kStopping as i32 {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"Debugger is stopping".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        (*this).m_maxScriptCacheSize =
            saturated_cast_usize_9ae6(optional_f64::value_or_f64_const(&raw const maxScriptsCacheSize, &mut f64::MAX));
        {
            rt::temp!(t_2, String16);
            DictionaryValue::setDouble(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_2.p(), maxScriptCacheSize_.p() as *const i8);
                    t_2.live()
                },
                (*this).m_maxScriptCacheSize as f64,
            );
        }
        {
            let mut t_4 = rt::room!(V8DebuggerId);
            rt::temp!(t_3, String16);
            V8DebuggerId::toString(t_3.p(), {
                t_4 = V8Debugger::debuggerIdFor(
                    (*this).m_debugger,
                    V8InspectorSessionImpl::contextGroupId((*this).m_session),
                );
                &raw const t_4
            });
            String16::v8_inspector_op_assign_String16_ref_3cee2(outDebuggerId, t_3.live())
        };
        if Self::enabled(this) {
            DispatchResponse::Success(ret);
            return;
        }
        let this_5 = V8InspectorImpl::client((*this).m_inspector);
        if !((**(this_5 as *const *const V8InspectorClient_vtable)).canExecuteScripts)(
            this_5,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
        ) {
            {
                rt::temp!(t_6, string);
                string::ctor_0(t_6.p(), c"Script execution is prohibited".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_6.live());
            }
            return;
        }
        Self::enableImpl(this);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn disable(ret: *mut DispatchResponse, this: *mut Self) {
        if !Self::enabled(this) {
            DispatchResponse::Success(ret);
            return;
        }
        map_String16_BreakpointInfo::clear(&raw mut (*this).m_urlBreakpoints);
        {
            rt::temp!(t_1, String16);
            DictionaryValue::remove((*this).m_state, {
                String16::ctor_i8_ptr(t_1.p(), breakpointHints_.p() as *const i8);
                t_1.live()
            });
        }
        {
            rt::temp!(t_2, String16);
            DictionaryValue::remove((*this).m_state, {
                String16::ctor_i8_ptr(t_2.p(), instrumentationBreakpoints.p() as *const i8);
                t_2.live()
            });
        }
        {
            rt::temp!(t_3, String16);
            DictionaryValue::setInteger(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_3.p(), pauseOnExceptionsState.p() as *const i8);
                    t_3.live()
                },
                NoBreakOnException as i32,
            );
        }
        {
            rt::temp!(t_4, String16);
            DictionaryValue::setInteger(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_4.p(), asyncCallStackDepth_.p() as *const i8);
                    t_4.live()
                },
                0,
            );
        }
        if (*this).m_breakpointsActive {
            V8Debugger::setBreakpointsActive((*this).m_debugger, false);
            (*this).m_breakpointsActive = false;
        }
        unordered_map_String16_vector_pair_i32_i32::clear(&raw mut (*this).m_blackboxedPositions);
        unique_ptr_V8Regex::reset(&raw mut (*this).m_blackboxPattern, std::ptr::null_mut::<V8Regex>());
        Self::resetBlackboxedStateCache(this);
        unordered_map_String16_vector_pair_i32_i32::clear(&raw mut (*this).m_skipList);
        unordered_map_String16_vector_pair_i32_i32::clear(&raw mut (*this).m_enterRanges);
        unordered_map_String16_4913::clear(&raw mut (*this).m_scripts);
        deque_CachedScript::clear(&raw mut (*this).m_cachedScripts);
        (*this).m_cachedScriptSize = 0;
        (*this).m_maxScriptCacheSize = 0;
        {
            rt::temp!(t_5, String16);
            DictionaryValue::setDouble(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_5.p(), maxScriptCacheSize_.p() as *const i8);
                    t_5.live()
                },
                0.0,
            );
        }
        let mut begin_1 = unordered_map_i32_String16::begin(&raw mut (*this).m_debuggerBreakpointIdToBreakpointId);
        let end_1 = unordered_map_i32_String16::end(&raw mut (*this).m_debuggerBreakpointIdToBreakpointId);
        while !op_eq___hash_map_iterator_a046_ref(begin_1, end_1) {
            let it: *const pair_const_i32_String16 = begin_1.op_deref();
            V8Debugger::removeBreakpoint((*this).m_debugger, (*it).first);
            __hash_map_iterator_a046::op_inc(&raw mut begin_1);
        }
        unordered_map_String16_vector_i32::clear(&raw mut (*this).m_breakpointIdToDebuggerBreakpointIds);
        unordered_map_i32_String16::clear(&raw mut (*this).m_debuggerBreakpointIdToBreakpointId);
        map_String16_0b86::clear(&raw mut (*this).m_wasmDisassemblies);
        V8Debugger::setAsyncCallStackDepth((*this).m_debugger, this, 0);
        Self::clearBreakDetails(this);
        (*this).m_skipAllPauses = false;
        (*this).m_skipAllPausesFromEmbedder = false;
        {
            rt::temp!(t_6, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_6.p(), skipAllPauses.p() as *const i8);
                    t_6.live()
                },
                false,
            );
        }
        {
            rt::temp!(t_7, String16);
            DictionaryValue::remove((*this).m_state, {
                String16::ctor_i8_ptr(t_7.p(), blackboxPattern_.p() as *const i8);
                t_7.live()
            });
        }
        (*this).m_enableState = Self::kDisabled;
        (*this).m_instrumentationFinished = true;
        {
            rt::temp!(t_8, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_8.p(), debuggerEnabled.p() as *const i8);
                    t_8.live()
                },
                false,
            );
        }
        V8Debugger::disable((*this).m_debugger);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn restore(this: *mut Self) {
        if {
            rt::temp!(t_1, String16);
            !DictionaryValue::booleanProperty(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), debuggerEnabled.p() as *const i8);
                    t_1.live()
                },
                false,
            )
        } {
            return;
        }
        let this_2 = V8InspectorImpl::client((*this).m_inspector);
        if !((**(this_2 as *const *const V8InspectorClient_vtable)).canExecuteScripts)(
            this_2,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
        ) {
            return;
        }
        Self::enableImpl(this);
        let mut maxScriptCacheSize: f64 = 0.0;
        {
            rt::temp!(t_3, String16);
            DictionaryValue::getDouble(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_3.p(), maxScriptCacheSize_.p() as *const i8);
                    t_3.live()
                },
                &raw mut maxScriptCacheSize,
            )
        };
        (*this).m_maxScriptCacheSize = saturated_cast_usize_9ae6(maxScriptCacheSize);
        let mut pauseState = NoBreakOnException as i32;
        {
            rt::temp!(t_4, String16);
            DictionaryValue::getInteger(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_4.p(), pauseOnExceptionsState.p() as *const i8);
                    t_4.live()
                },
                &raw mut pauseState,
            )
        };
        Self::setPauseOnExceptionsImpl(this, pauseState);
        Self::updateSkipAllPauses(this);
        let mut asyncCallStackDepth: i32 = 0;
        {
            rt::temp!(t_5, String16);
            DictionaryValue::getInteger(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_5.p(), asyncCallStackDepth_.p() as *const i8);
                    t_5.live()
                },
                &raw mut asyncCallStackDepth,
            )
        };
        V8Debugger::setAsyncCallStackDepth((*this).m_debugger, this, asyncCallStackDepth);
        let mut blackboxPattern = rt::room!(String16);
        String16::ctor(&raw mut blackboxPattern);
        let _blackboxPattern = rt::guard(&raw mut blackboxPattern);
        if {
            rt::temp!(t_6, String16);
            DictionaryValue::getString(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_6.p(), blackboxPattern_.p() as *const i8);
                    t_6.live()
                },
                &raw mut blackboxPattern,
            )
        } {
            {
                rt::temp!(t_7, DispatchResponse);
                Self::setBlackboxPattern(t_7.p(), this, &raw const blackboxPattern);
                t_7.live()
            };
        }
        {
            rt::temp!(t_8, String16);
            (*this).m_skipAnonymousScripts = DictionaryValue::booleanProperty(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_8.p(), skipAnonymousScripts.p() as *const i8);
                    t_8.live()
                },
                false,
            );
        }
    }

    pub unsafe fn setBreakpointsActive(ret: *mut DispatchResponse, this: *mut Self, active: bool) {
        {
            rt::temp!(t_1, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), breakpointsActiveWhenEnabled.p() as *const i8);
                    t_1.live()
                },
                active,
            );
        }
        if !Self::enabled(this) {
            DispatchResponse::Success(ret);
            return;
        }
        if (*this).m_breakpointsActive == active {
            DispatchResponse::Success(ret);
            return;
        }
        (*this).m_breakpointsActive = active;
        V8Debugger::setBreakpointsActive((*this).m_debugger, active);
        if !active && !vector_b469::empty(&raw const (*this).m_breakReason) {
            Self::clearBreakDetails(this);
            V8Debugger::setPauseOnNextCall(
                (*this).m_debugger,
                false,
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
            );
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setSkipAllPauses(ret: *mut DispatchResponse, this: *mut Self, skip: bool) {
        {
            rt::temp!(t_1, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), skipAllPauses.p() as *const i8);
                    t_1.live()
                },
                skip,
            );
        }
        Self::updateSkipAllPauses(this);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setSkipAllPausesForInternalUse(this: *mut Self, skip: bool) {
        (*this).m_skipAllPausesFromEmbedder = skip;
        Self::updateSkipAllPauses(this);
    }

    pub unsafe fn updateSkipAllPauses(this: *mut Self) {
        {
            rt::temp!(t_1, String16);
            (*this).m_skipAllPauses = (*this).m_skipAllPausesFromEmbedder
                || DictionaryValue::booleanProperty(
                    (*this).m_state,
                    {
                        String16::ctor_i8_ptr(t_1.p(), skipAllPauses.p() as *const i8);
                        t_1.live()
                    },
                    false,
                );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher {
    pub regex_: unique_ptr_V8Regex,
    pub type_: BreakpointType,
    pub selector_: *const String16,
}

impl rt::Destroy for Matcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher) { Matcher::dtor(this) }
}

impl Matcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_V8Regex::dtor(&raw mut (*this).regex_); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        inspector: *mut V8InspectorImpl,
        type_: BreakpointType,
        selector: *const String16,
    ) {
        (*this).regex_ = unique_ptr_V8Regex::new_default_delete_V8Regex_0();
        (*this).type_ = type_;
        (*this).selector_ = selector;
        if type_ == breakpoint_type::kByUrlRegex {
            unique_ptr_V8Regex::op_assign_unique_ptr_V8Regex_ref(
                &raw mut (*this).regex_,
                &mut rt::scoped(make_unique_V8Regex_b3db(inspector, selector, true)).0,
            );
        }
    }

    #[inline]
    pub unsafe fn matches(this: *mut Self, script: *const V8DebuggerScript) -> bool {
        match (*this).type_ {
            breakpoint_type::kByUrl => String16::op_eq(V8DebuggerScript::sourceURL(script), (*this).selector_),
            breakpoint_type::kByScriptHash => String16::op_eq(V8DebuggerScript::hash(script), (*this).selector_),
            breakpoint_type::kByUrlRegex => {
                V8Regex::match_(
                    (*this).regex_.op_arrow(),
                    V8DebuggerScript::sourceURL(script),
                    0,
                    std::ptr::null_mut::<i32>(),
                ) != -1
            }
            breakpoint_type::kByScriptId => String16::op_eq(V8DebuggerScript::scriptId(script), (*this).selector_),
            _ => false,
        }
    }
}

impl V8DebuggerAgentImpl {
    pub unsafe fn setBreakpointByUrl(
        ret: *mut DispatchResponse,
        this: *mut Self,
        lineNumber: i32,
        optionalURL: *mut optional_String16,
        optionalURLRegex: *mut optional_String16,
        optionalScriptHash: *mut optional_String16,
        mut optionalColumnNumber: optional_i32,
        optionalCondition: *mut optional_String16,
        embedderBreakpointId: *const String16,
        outBreakpointId: *mut String16,
        locations: *mut unique_ptr_vector_unique_ptr_Location,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        unique_ptr_vector_unique_ptr_Location::op_assign(
            locations,
            &mut rt::scoped(make_unique_vector_unique_ptr_Location_0()).0,
        );
        let specified: i32 =
            (if __optional_storage_base_String16::has_value(&raw const (*optionalURL).base.base.base.base.base) {
                1i32
            } else {
                0i32
            })
            .wrapping_add(
                if __optional_storage_base_String16::has_value(&raw const (*optionalURLRegex).base.base.base.base.base)
                {
                    1
                } else {
                    0
                },
            )
            .wrapping_add(
                if __optional_storage_base_String16::has_value(
                    &raw const (*optionalScriptHash).base.base.base.base.base,
                ) {
                    1
                } else {
                    0
                },
            );
        if specified != 1 {
            {
                rt::temp!(t_2, string);
                string::ctor_0(
                    t_2.p(),
                    c"Either url or urlRegex or scriptHash must be specified.".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        let mut columnNumber: i32 = 0;
        if optionalColumnNumber.base.base.base.base.base.__Cr_has_value_const_aec2f() {
            columnNumber = *optional_i32::value(&raw mut optionalColumnNumber);
            if columnNumber < 0 {
                {
                    rt::temp!(t_3, string);
                    string::ctor_0(t_3.p(), c"Incorrect column number".as_ptr(), rt::zeroed!(allocator_i8));
                    DispatchResponse::ServerError(ret, t_3.live());
                }
                return;
            }
        }
        let mut type_: BreakpointType = breakpoint_type::kByUrl;
        let mut selector = rt::room!(String16);
        String16::ctor(&raw mut selector);
        let _selector = rt::guard(&raw mut selector);
        if __optional_storage_base_String16::has_value(&raw const (*optionalURLRegex).base.base.base.base.base) {
            String16::v8_inspector_op_assign_String16_ref_1bcf5(
                &raw mut selector,
                optional_String16::value(optionalURLRegex),
            );
            type_ = breakpoint_type::kByUrlRegex;
        } else if __optional_storage_base_String16::has_value(&raw const (*optionalURL).base.base.base.base.base) {
            String16::v8_inspector_op_assign_String16_ref_1bcf5(
                &raw mut selector,
                optional_String16::value(optionalURL),
            );
            type_ = breakpoint_type::kByUrl;
        } else if __optional_storage_base_String16::has_value(&raw const (*optionalScriptHash).base.base.base.base.base)
        {
            String16::v8_inspector_op_assign_String16_ref_1bcf5(
                &raw mut selector,
                optional_String16::value(optionalScriptHash),
            );
            type_ = breakpoint_type::kByScriptHash;
        }
        let mut breakpoint_info = rt::room!(V8DebuggerAgentImpl_BreakpointInfo);
        V8DebuggerAgentImpl_BreakpointInfo::ctor(&raw mut breakpoint_info);
        let _breakpoint_info = rt::guard(&raw mut breakpoint_info);
        breakpoint_info.breakpoint_type = type_;
        breakpoint_info.line_number = lineNumber;
        breakpoint_info.column_number = optionalColumnNumber;
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut breakpoint_info.selector, &raw const selector);
        let mut condition = rt::room!(String16);
        {
            rt::temp!(t_4, String16);
            String16::ctor(t_4.p());
            optional_String16::value_or_String16(&raw mut condition, optionalCondition, t_4.live());
        }
        let _condition = rt::guard(&raw mut condition);
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut breakpoint_info.condition, &raw const condition);
        let mut breakpointId = rt::room!(String16);
        if String16::isEmpty(embedderBreakpointId) {
            generateBreakpointId_String16_ref(
                &raw mut breakpointId,
                type_,
                &raw const selector,
                lineNumber,
                columnNumber,
            );
        } else {
            String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut breakpointId, embedderBreakpointId);
        }
        let _breakpointId = rt::guard(&raw mut breakpointId);
        if op_ne___map_iterator_1bb1_ref(
            map_String16_BreakpointInfo::find(&raw mut (*this).m_urlBreakpoints, &raw const breakpointId),
            map_String16_BreakpointInfo::end(&raw mut (*this).m_urlBreakpoints),
        ) {
            {
                rt::temp!(t_5, string);
                string::ctor_0(
                    t_5.p(),
                    c"Breakpoint at specified location already exists.".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::ServerError(ret, t_5.live());
            }
            return;
        }
        let mut matcher = rt::room!(Matcher);
        Matcher::ctor(&raw mut matcher, (*this).m_inspector, type_, &raw const selector);
        let _matcher = rt::guard(&raw mut matcher);
        let mut allScriptIds = vector_String16::new();
        let _allScriptIds = rt::guard(&raw mut allScriptIds);
        vector_String16::reserve(
            &raw mut allScriptIds,
            unordered_map_String16_4913::size(&raw const (*this).m_scripts),
        );
        let mut begin_1 = unordered_map_String16_4913::begin(&raw mut (*this).m_scripts);
        let end_1 = unordered_map_String16_4913::end(&raw mut (*this).m_scripts);
        while !op_eq___hash_map_iterator_b1e8_ref(begin_1, end_1) {
            let scriptIter: *const pair_const_String16_041c = begin_1.op_deref();
            vector_String16::__Cr_push_back_String16_ref_5dfd9(&raw mut allScriptIds, &raw const (*scriptIter).first);
            __hash_map_iterator_b1e8::op_inc(&raw mut begin_1);
        }
        let mut hint = unique_ptr_DictionaryValue::new_default_delete_DictionaryValue_0();
        let _hint = rt::guard(&raw mut hint);
        for scriptId in rt::each(
            vector_String16::begin(&raw mut allScriptIds).__i_,
            vector_String16::end(&raw mut allScriptIds).__i_,
        ) {
            let mut script = shared_ptr_V8DebuggerScript::new();
            let _script = rt::guard(&raw mut script);
            {
                let mut no_gc = rt::room!(DisallowGarbageCollectionScope);
                DisallowGarbageCollectionScope::ctor(&raw mut no_gc);
                let _no_gc = rt::guard(&raw mut no_gc);
                if !Self::getScriptById(this, scriptId, &raw const no_gc).is_null() {
                    shared_ptr_V8DebuggerScript::op_assign(
                        &raw mut script,
                        *unordered_map_String16_4913::at(&raw mut (*this).m_scripts, scriptId),
                    );
                }
            }
            if !script.to_bool() {
                continue;
            }
            let isMatch = Matcher::matches(&raw mut matcher, script.op_deref());
            if !isMatch {
                continue;
            }
            if !Self::enabled(this) {
                {
                    rt::temp!(t_6, string);
                    string::ctor_0(
                        t_6.p(),
                        c"Debugger domain disabled during setBreakpoint".as_ptr(),
                        rt::zeroed!(allocator_i8),
                    );
                    DispatchResponse::ServerError(ret, t_6.live());
                }
                return;
            }
            let mut adjustedLineNumber = lineNumber;
            let mut adjustedColumnNumber = columnNumber;
            if hint.to_bool() {
                adjustBreakpointLocation(
                    script.op_deref(),
                    hint.get(),
                    &raw mut adjustedLineNumber,
                    &raw mut adjustedColumnNumber,
                );
            }
            let mut location = Self::setBreakpointImpl_String16_ref(
                this,
                &raw const breakpointId,
                scriptId,
                &raw const condition,
                adjustedLineNumber,
                adjustedColumnNumber,
            );
            let _location = rt::guard(&raw mut location);
            if !Self::enabled(this) {
                {
                    rt::temp!(t_7, string);
                    string::ctor_0(
                        t_7.p(),
                        c"Debugger domain disabled during setBreakpoint".as_ptr(),
                        rt::zeroed!(allocator_i8),
                    );
                    DispatchResponse::ServerError(ret, t_7.live());
                }
                return;
            }
            // We need to look up the script again because setBreakpointImpl might have
            // triggered GC
            if location.to_bool() && type_ != breakpoint_type::kByUrlRegex {
                let mut is_active: bool = false;
                {
                    let mut no_gc = rt::room!(DisallowGarbageCollectionScope);
                    DisallowGarbageCollectionScope::ctor(&raw mut no_gc);
                    let _no_gc_2 = rt::guard(&raw mut no_gc);
                    is_active = !Self::getScriptById(this, scriptId, &raw const no_gc).is_null();
                }
                if is_active {
                    unique_ptr_DictionaryValue::op_assign(
                        &raw mut hint,
                        &mut rt::scoped(breakpointHint(
                            script.op_deref(),
                            lineNumber,
                            columnNumber,
                            crate::gen_::src::inspector::protocol::Debugger::Location::getLineNumber(
                                location.op_arrow(),
                            ),
                            crate::gen_::src::inspector::protocol::Debugger::Location::getColumnNumber(
                                location.op_arrow(),
                                adjustedColumnNumber,
                            ),
                        ))
                        .0,
                    );
                }
            }
            if location.to_bool() {
                vector_unique_ptr_Location::emplace_back_unique_ptr_Location(
                    (*locations).op_arrow(),
                    &raw mut location,
                );
            }
        }
        if hint.to_bool() {
            let breakpointHints: *mut DictionaryValue = {
                rt::temp!(t_8, String16);
                getOrCreateObject((*this).m_state, {
                    String16::ctor_i8_ptr(t_8.p(), breakpointHints_.p() as *const i8);
                    t_8.live()
                })
            };
            DictionaryValue::setObject(
                breakpointHints,
                &raw const breakpointId,
                unique_ptr_DictionaryValue::new(&raw mut hint),
            );
        }
        V8DebuggerAgentImpl_BreakpointInfo::op_assign(
            map_String16_BreakpointInfo::op_index(&raw mut (*this).m_urlBreakpoints, &raw const breakpointId),
            &raw mut breakpoint_info,
        );
        String16::v8_inspector_op_assign_String16_ref_1bcf5(outBreakpointId, &raw const breakpointId);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setBreakpoint(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut location: unique_ptr_Location,
        optionalCondition: *mut optional_String16,
        outBreakpointId: *mut String16,
        actualLocation: *mut unique_ptr_Location,
    ) {
        let _location = rt::guard(&raw mut location);
        let mut breakpointId = rt::room!(String16);
        {
            rt::temp!(t_1, String16);
            crate::gen_::src::inspector::protocol::Debugger::Location::getScriptId(t_1.p(), location.op_arrow());
            generateBreakpointId_String16_ref(
                &raw mut breakpointId,
                breakpoint_type::kByScriptId,
                t_1.live(),
                crate::gen_::src::inspector::protocol::Debugger::Location::getLineNumber(location.op_arrow()),
                crate::gen_::src::inspector::protocol::Debugger::Location::getColumnNumber(location.op_arrow(), 0),
            );
        }
        let _breakpointId = rt::guard(&raw mut breakpointId);
        if !Self::enabled(this) {
            {
                rt::temp!(t_2, string);
                string::ctor_0(t_2.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        if !op_eq___hash_map_iterator_8b84_ref(
            unordered_map_String16_vector_i32::find(
                &raw mut (*this).m_breakpointIdToDebuggerBreakpointIds,
                &raw const breakpointId,
            ),
            unordered_map_String16_vector_i32::end(&raw mut (*this).m_breakpointIdToDebuggerBreakpointIds),
        ) {
            {
                rt::temp!(t_3, string);
                string::ctor_0(
                    t_3.p(),
                    c"Breakpoint at specified location already exists.".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::ServerError(ret, t_3.live());
            }
            return;
        }
        {
            rt::temp!(t_4, String16);
            rt::temp!(t_6, String16);
            rt::temp!(t_5, String16);
            rt::temp!(t_7, unique_ptr_Location);
            crate::gen_::src::inspector::protocol::Debugger::Location::getScriptId(t_4.p(), location.op_arrow());
            *t_7.p() = Self::setBreakpointImpl_String16_ref(
                this,
                &raw const breakpointId,
                t_4.live(),
                {
                    optional_String16::value_or_String16(t_5.p(), optionalCondition, {
                        String16::ctor(t_6.p());
                        t_6.live()
                    });
                    t_5.live()
                },
                crate::gen_::src::inspector::protocol::Debugger::Location::getLineNumber(location.op_arrow()),
                crate::gen_::src::inspector::protocol::Debugger::Location::getColumnNumber(location.op_arrow(), 0),
            );
            unique_ptr_Location::op_assign(actualLocation, t_7.live())
        };
        if !(*actualLocation).to_bool() {
            {
                rt::temp!(t_8, string);
                string::ctor_0(t_8.p(), c"Could not resolve breakpoint".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_8.live());
            }
            return;
        }
        String16::v8_inspector_op_assign_String16_ref_1bcf5(outBreakpointId, &raw const breakpointId);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setBreakpointOnFunctionCall(
        ret: *mut DispatchResponse,
        this: *mut Self,
        functionObjectId: *const String16,
        optionalCondition: *mut optional_String16,
        outBreakpointId: *mut String16,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        rt::large!(scope, InjectedScript_ObjectScope);
        InjectedScript_ObjectScope::ctor(scope, (*this).m_session, functionObjectId);
        let _scope = rt::guard(scope);
        let mut response = rt::room!(DispatchResponse);
        InjectedScript_Scope::initialize(&raw mut response, scope as *mut InjectedScript_Scope);
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        if !Value::IsFunction(Local_Value::op_arrow(&InjectedScript_ObjectScope::object(scope))) {
            {
                rt::temp!(t_2, string);
                string::ctor_0(t_2.p(), c"Could not find function with given id".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        let function = Local_Function::Cast_Value(InjectedScript_ObjectScope::object(scope));
        let mut breakpointId = rt::room!(String16);
        generateBreakpointId(&raw mut breakpointId, breakpoint_type::kBreakpointAtEntry, function);
        let _breakpointId = rt::guard(&raw mut breakpointId);
        if !op_eq___hash_map_iterator_8b84_ref(
            unordered_map_String16_vector_i32::find(
                &raw mut (*this).m_breakpointIdToDebuggerBreakpointIds,
                &raw const breakpointId,
            ),
            unordered_map_String16_vector_i32::end(&raw mut (*this).m_breakpointIdToDebuggerBreakpointIds),
        ) {
            {
                rt::temp!(t_3, string);
                string::ctor_0(
                    t_3.p(),
                    c"Breakpoint at specified location already exists.".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::ServerError(ret, t_3.live());
            }
            return;
        }
        let condition: Local_String_ = {
            rt::temp!(t_5, String16);
            rt::temp!(t_4, String16);
            toV8String((*this).m_isolate, {
                optional_String16::value_or_String16(t_4.p(), optionalCondition, {
                    String16::ctor(t_5.p());
                    t_5.live()
                });
                t_4.live()
            })
        };
        Self::setBreakpointImpl(this, &raw const breakpointId, function, condition);
        String16::v8_inspector_op_assign_String16_ref_1bcf5(outBreakpointId, &raw const breakpointId);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setInstrumentationBreakpoint(
        ret: *mut DispatchResponse,
        this: *mut Self,
        instrumentation: *const String16,
        outBreakpointId: *mut String16,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let mut breakpointId = rt::room!(String16);
        generateInstrumentationBreakpointId(&raw mut breakpointId, instrumentation);
        let _breakpointId = rt::guard(&raw mut breakpointId);
        let breakpoints: *mut DictionaryValue = {
            rt::temp!(t_2, String16);
            getOrCreateObject((*this).m_state, {
                String16::ctor_i8_ptr(t_2.p(), instrumentationBreakpoints.p() as *const i8);
                t_2.live()
            })
        };
        if !DictionaryValue::get(breakpoints, &raw const breakpointId).is_null() {
            {
                rt::temp!(t_3, string);
                string::ctor_0(
                    t_3.p(),
                    c"Instrumentation breakpoint is already enabled.".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::ServerError(ret, t_3.live());
            }
            return;
        }
        DictionaryValue::setBoolean(breakpoints, &raw const breakpointId, true);
        String16::v8_inspector_op_assign_String16_ref_1bcf5(outBreakpointId, &raw const breakpointId);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn removeBreakpoint(ret: *mut DispatchResponse, this: *mut Self, breakpointId: *const String16) {
        if !Self::enabled(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let mut type_: BreakpointType = 0;
        let mut selector = rt::room!(String16);
        String16::ctor(&raw mut selector);
        let _selector = rt::guard(&raw mut selector);
        let url_breakpoint = map_String16_BreakpointInfo::find(&raw mut (*this).m_urlBreakpoints, breakpointId);
        if op_ne___map_iterator_1bb1_ref(
            url_breakpoint,
            map_String16_BreakpointInfo::end(&raw mut (*this).m_urlBreakpoints),
        ) {
            type_ = (*__map_iterator_1bb1::op_arrow(&raw const url_breakpoint)).second.breakpoint_type;
            String16::v8_inspector_op_assign_String16_ref_1bcf5(
                &raw mut selector,
                &raw const (*__map_iterator_1bb1::op_arrow(&raw const url_breakpoint)).second.selector,
            );
            map_String16_BreakpointInfo::erase(&raw mut (*this).m_urlBreakpoints, url_breakpoint);
        } else {
            if !parseBreakpointId(
                breakpointId,
                &raw mut type_,
                &raw mut selector,
                std::ptr::null_mut::<i32>(),
                std::ptr::null_mut::<i32>(),
            ) {
                DispatchResponse::Success(ret);
                return;
            }
            if type_ == breakpoint_type::kInstrumentationBreakpoint {
                let breakpoints: *mut DictionaryValue = {
                    rt::temp!(t_2, String16);
                    DictionaryValue::getObject((*this).m_state, {
                        String16::ctor_i8_ptr(t_2.p(), instrumentationBreakpoints.p() as *const i8);
                        t_2.live()
                    })
                };
                if !breakpoints.is_null() {
                    DictionaryValue::remove(breakpoints, breakpointId);
                }
            }
        }
        let mut matcher = rt::room!(Matcher);
        Matcher::ctor(&raw mut matcher, (*this).m_inspector, type_, &raw const selector);
        let _matcher = rt::guard(&raw mut matcher);
        let breakpointHints: *mut DictionaryValue = {
            rt::temp!(t_3, String16);
            DictionaryValue::getObject((*this).m_state, {
                String16::ctor_i8_ptr(t_3.p(), breakpointHints_.p() as *const i8);
                t_3.live()
            })
        };
        if !breakpointHints.is_null() {
            DictionaryValue::remove(breakpointHints, breakpointId);
        }
        // Get a list of scripts to remove breakpoints.
        // TODO(duongn): we can do better here if from breakpoint id we can tell it is
        // not Wasm breakpoint.
        let mut allScriptIds = vector_String16::new();
        let _allScriptIds = rt::guard(&raw mut allScriptIds);
        vector_String16::reserve(
            &raw mut allScriptIds,
            unordered_map_String16_4913::size(&raw const (*this).m_scripts),
        );
        let mut begin_1 = unordered_map_String16_4913::begin(&raw mut (*this).m_scripts);
        let end_1 = unordered_map_String16_4913::end(&raw mut (*this).m_scripts);
        while !op_eq___hash_map_iterator_b1e8_ref(begin_1, end_1) {
            let scriptIter: *const pair_const_String16_041c = begin_1.op_deref();
            vector_String16::__Cr_push_back_String16_ref_5dfd9(&raw mut allScriptIds, &raw const (*scriptIter).first);
            __hash_map_iterator_b1e8::op_inc(&raw mut begin_1);
        }
        let isInstrumentation: bool = type_ == breakpoint_type::kInstrumentationBreakpoint;
        let mut scripts = vector_shared_ptr_V8DebuggerScript::new();
        let _scripts = rt::guard(&raw mut scripts);
        for scriptId in rt::each(
            vector_String16::begin(&raw mut allScriptIds).__i_,
            vector_String16::end(&raw mut allScriptIds).__i_,
        ) {
            let mut script = shared_ptr_V8DebuggerScript::new();
            let _script = rt::guard(&raw mut script);
            {
                let mut no_gc = rt::room!(DisallowGarbageCollectionScope);
                DisallowGarbageCollectionScope::ctor(&raw mut no_gc);
                let _no_gc = rt::guard(&raw mut no_gc);
                if !Self::getScriptById(this, scriptId, &raw const no_gc).is_null() {
                    shared_ptr_V8DebuggerScript::op_assign(
                        &raw mut script,
                        *unordered_map_String16_4913::at(&raw mut (*this).m_scripts, scriptId),
                    );
                }
            }
            if !script.to_bool() {
                continue;
            }
            let isMatch = Matcher::matches(&raw mut matcher, script.op_deref());
            if !isMatch && !isInstrumentation {
                continue;
            }
            if !Self::enabled(this) {
                {
                    rt::temp!(t_4, string);
                    string::ctor_0(
                        t_4.p(),
                        c"Debugger domain disabled during removeBreakpoint".as_ptr(),
                        rt::zeroed!(allocator_i8),
                    );
                    DispatchResponse::ServerError(ret, t_4.live());
                }
                return;
            }
            if V8DebuggerScript::getLanguage(script.op_arrow()) == v8_debugger_script_language::WebAssembly {
                vector_shared_ptr_V8DebuggerScript::push_back(&raw mut scripts, &raw const script);
            }
        }
        Self::removeBreakpointImpl(this, breakpointId, &raw const scripts);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn removeBreakpointImpl(
        this: *mut Self,
        breakpointId: *const String16,
        scripts: *const vector_shared_ptr_V8DebuggerScript,
    ) {
        let debuggerBreakpointIdsIterator = unordered_map_String16_vector_i32::find(
            &raw mut (*this).m_breakpointIdToDebuggerBreakpointIds,
            breakpointId,
        );
        if op_eq___hash_map_iterator_8b84_ref(
            debuggerBreakpointIdsIterator,
            unordered_map_String16_vector_i32::end(&raw mut (*this).m_breakpointIdToDebuggerBreakpointIds),
        ) {
            return;
        }
        let range_1: *mut vector_i32 = &raw mut (*debuggerBreakpointIdsIterator.op_arrow()).second;
        for id in rt::each(vector_i32::begin(range_1).__i_, vector_i32::end(range_1).__i_) {
            for script in rt::each(
                vector_shared_ptr_V8DebuggerScript::begin(scripts).__i_,
                vector_shared_ptr_V8DebuggerScript::end_const(scripts).__i_,
            ) {
                V8DebuggerScript::removeWasmBreakpoint((*script).op_arrow(), *id);
            }
            V8Debugger::removeBreakpoint((*this).m_debugger, *id);
            unordered_map_i32_String16::erase(&raw mut (*this).m_debuggerBreakpointIdToBreakpointId, id);
        }
        unordered_map_String16_vector_i32::erase(&raw mut (*this).m_breakpointIdToDebuggerBreakpointIds, breakpointId);
    }

    pub unsafe fn getPossibleBreakpoints(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut start: unique_ptr_Location,
        mut end: unique_ptr_Location,
        restrictToFunction: optional_bool,
        locations: *mut unique_ptr_vector_unique_ptr_BreakLocation,
    ) {
        let _start = rt::guard(&raw mut start);
        let _end = rt::guard(&raw mut end);
        let mut scriptId = rt::room!(String16);
        crate::gen_::src::inspector::protocol::Debugger::Location::getScriptId(&raw mut scriptId, start.op_arrow());
        let _scriptId = rt::guard(&raw mut scriptId);
        if crate::gen_::src::inspector::protocol::Debugger::Location::getLineNumber(start.op_arrow()) < 0
            || crate::gen_::src::inspector::protocol::Debugger::Location::getColumnNumber(start.op_arrow(), 0) < 0
        {
            {
                rt::temp!(t_1, string);
                string::ctor_0(
                    t_1.p(),
                    c"start.lineNumber and start.columnNumber should be >= 0".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let mut v8Start = rt::room!(Location);
        Location::ctor_i32(
            &raw mut v8Start,
            crate::gen_::src::inspector::protocol::Debugger::Location::getLineNumber(start.op_arrow()),
            crate::gen_::src::inspector::protocol::Debugger::Location::getColumnNumber(start.op_arrow(), 0),
        );
        let mut v8End = rt::room!(Location);
        Location::ctor(&raw mut v8End);
        if end.to_bool() {
            if {
                rt::temp!(t_2, String16);
                crate::gen_::src::inspector::protocol::Debugger::Location::getScriptId(t_2.p(), end.op_arrow());
                String16::op_ne(t_2.live(), &raw const scriptId)
            } {
                {
                    rt::temp!(t_3, string);
                    string::ctor_0(
                        t_3.p(),
                        c"Locations should contain the same scriptId".as_ptr(),
                        rt::zeroed!(allocator_i8),
                    );
                    DispatchResponse::ServerError(ret, t_3.live());
                }
                return;
            }
            let line = crate::gen_::src::inspector::protocol::Debugger::Location::getLineNumber(end.op_arrow());
            let column = crate::gen_::src::inspector::protocol::Debugger::Location::getColumnNumber(end.op_arrow(), 0);
            if line < 0 || column < 0 {
                {
                    rt::temp!(t_4, string);
                    string::ctor_0(
                        t_4.p(),
                        c"end.lineNumber and end.columnNumber should be >= 0".as_ptr(),
                        rt::zeroed!(allocator_i8),
                    );
                    DispatchResponse::ServerError(ret, t_4.live());
                }
                return;
            }
            {
                let mut t_5 = rt::room!(Location);
                Location::ctor_i32(&raw mut t_5, line, column);
                v8End = t_5;
            }
        }
        let mut script = shared_ptr_V8DebuggerScript::new();
        let _script = rt::guard(&raw mut script);
        {
            let mut no_gc = rt::room!(DisallowGarbageCollectionScope);
            DisallowGarbageCollectionScope::ctor(&raw mut no_gc);
            let _no_gc = rt::guard(&raw mut no_gc);
            if !Self::getScriptById(this, &raw const scriptId, &raw const no_gc).is_null() {
                shared_ptr_V8DebuggerScript::op_assign(
                    &raw mut script,
                    *unordered_map_String16_4913::at(&raw mut (*this).m_scripts, &raw const scriptId),
                );
            }
        }
        if !script.to_bool() {
            {
                rt::temp!(t_6, string);
                string::ctor_0(t_6.p(), c"Script not found".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_6.live());
            }
            return;
        }
        let mut v8Locations = __Cr_vector_BreakLocation_10815::new();
        let _v8Locations = rt::guard(&raw mut v8Locations);
        {
            let _handleScope = rt::scoped(HandleScope::new((*this).m_isolate));
            let contextId = V8DebuggerScript::executionContextId(script.op_arrow());
            let mut inspected = V8InspectorImpl::getContext((*this).m_inspector, contextId);
            let _inspected = rt::guard(&raw mut inspected);
            if !inspected.to_bool() {
                {
                    rt::temp!(t_7, string);
                    string::ctor_0(t_7.p(), c"Cannot retrive script context".as_ptr(), rt::zeroed!(allocator_i8));
                    DispatchResponse::ServerError(ret, t_7.live());
                }
                return;
            }
            let mut contextScope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut contextScope, InspectedContext::context(inspected.op_arrow()));
            let _contextScope = rt::guard(&raw mut contextScope);
            let mut microtasks = rt::room!(MicrotasksScope);
            MicrotasksScope::ctor(
                &raw mut microtasks,
                InspectedContext::context(inspected.op_arrow()),
                MicrotasksScope::kDoNotRunMicrotasks,
            );
            let _microtasks = rt::guard(&raw mut microtasks);
            let mut tryCatch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut tryCatch, (*this).m_isolate);
            let _tryCatch = rt::guard(&raw mut tryCatch);
            V8DebuggerScript::getPossibleBreakpoints(
                script.op_arrow(),
                &raw const v8Start,
                &raw const v8End,
                optional_bool::value_or_bool_const(&raw const restrictToFunction, &mut false),
                &raw mut v8Locations,
            );
        }
        unique_ptr_vector_unique_ptr_BreakLocation::op_assign(locations, &mut rt::scoped(make_unique_74e8()).0);
        // TODO(1106269): Return an error instead of capping the number of
        // breakpoints.
        let numBreakpointsToSend: usize =
            __Cr_vector_BreakLocation_10815::size(&raw const v8Locations).min(kMaxNumBreakpoints);
        for i in 0..numBreakpointsToSend {
            let mut breakLocation =
                BreakLocation_BreakLocationBuilder_6::build(BreakLocation_BreakLocationBuilder_6::setColumnNumber(
                    BreakLocation_BreakLocationBuilder_2::setLineNumber(
                        BreakLocation_BreakLocationBuilder_0::setScriptId(
                            &mut rt::scoped(BreakLocation::create()).0,
                            &raw const scriptId,
                        ),
                        Location::GetLineNumber(
                            __Cr_vector_BreakLocation_10815::op_index(&raw mut v8Locations, i) as *const Location
                        ),
                    ),
                    Location::GetColumnNumber(
                        __Cr_vector_BreakLocation_10815::op_index(&raw mut v8Locations, i) as *const Location
                    ),
                ));
            let _breakLocation = rt::guard(&raw mut breakLocation);
            if (*__Cr_vector_BreakLocation_10815::op_index(&raw mut v8Locations, i)).type_() as i32
                != kCommonBreakLocation as i32
            {
                {
                    rt::temp!(t_8, String16);
                    BreakLocation::setType(breakLocation.op_arrow(), {
                        breakLocationType(
                            t_8.p(),
                            (*__Cr_vector_BreakLocation_10815::op_index(&raw mut v8Locations, i)).type_(),
                        );
                        t_8.live()
                    });
                }
            }
            vector_unique_ptr_BreakLocation::emplace_back_unique_ptr_BreakLocation(
                (*locations).op_arrow(),
                &raw mut breakLocation,
            );
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn continueToLocation(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut location: unique_ptr_Location,
        targetCallFrames: *mut optional_String16,
    ) {
        let _location = rt::guard(&raw mut location);
        if !Self::enabled(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        if !Self::isPaused(this) {
            {
                rt::temp!(t_2, string);
                string::ctor_0(t_2.p(), kDebuggerNotPaused.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        let mut script = shared_ptr_V8DebuggerScript::new();
        let _script = rt::guard(&raw mut script);
        {
            let mut no_gc = rt::room!(DisallowGarbageCollectionScope);
            DisallowGarbageCollectionScope::ctor(&raw mut no_gc);
            let _no_gc = rt::guard(&raw mut no_gc);
            if {
                rt::temp!(t_3, String16);
                crate::gen_::src::inspector::protocol::Debugger::Location::getScriptId(t_3.p(), location.op_arrow());
                !Self::getScriptById(this, t_3.live(), &raw const no_gc).is_null()
            } {
                {
                    rt::temp!(t_4, String16);
                    crate::gen_::src::inspector::protocol::Debugger::Location::getScriptId(
                        t_4.p(),
                        location.op_arrow(),
                    );
                    shared_ptr_V8DebuggerScript::op_assign(
                        &raw mut script,
                        *unordered_map_String16_4913::at(&raw mut (*this).m_scripts, t_4.live()),
                    )
                };
            }
        }
        if !script.to_bool() {
            {
                rt::temp!(t_5, string);
                string::ctor_0(t_5.p(), c"Cannot continue to specified location".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_5.live());
            }
            return;
        }
        let contextId = V8DebuggerScript::executionContextId(script.op_arrow());
        let mut inspected = V8InspectorImpl::getContext((*this).m_inspector, contextId);
        let _inspected = rt::guard(&raw mut inspected);
        if !inspected.to_bool() {
            {
                rt::temp!(t_6, string);
                string::ctor_0(t_6.p(), c"Cannot continue to specified location".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_6.live());
            }
            return;
        }
        unordered_map_String16_vector_pair_i32_i32::clear(&raw mut (*this).m_skipList);
        let _handleScope = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut contextScope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut contextScope, InspectedContext::context(inspected.op_arrow()));
        let _contextScope = rt::guard(&raw mut contextScope);
        let wasInstrumentationFinished = (*this).m_instrumentationFinished;
        (*this).m_instrumentationFinished = true;
        {
            rt::temp!(t_7, String16);
            V8Debugger::continueToLocation(
                ret,
                (*this).m_debugger,
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
                script.get(),
                unique_ptr_Location::new(&raw mut location),
                {
                    optional_String16::value_or_i8_ptr_ref(t_7.p(), targetCallFrames, Any.p());
                    t_7.live()
                },
            );
        }
        let _response = rt::guard(ret);
        if !DispatchResponse::IsSuccess(ret) {
            (*this).m_instrumentationFinished = wasInstrumentationFinished;
        }
        _response.forget();
    }

    pub unsafe fn getStackTrace(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut inStackTraceId: __Cr_unique_ptr_StackTraceId_8b5b0,
        outStackTrace: *mut __Cr_unique_ptr_StackTrace_d8333,
    ) {
        let _inStackTraceId = rt::guard(&raw mut inStackTraceId);
        let mut isOk: bool = false;
        let id: isize = {
            rt::temp!(t_1, String16);
            StackTraceId::getId(t_1.p(), inStackTraceId.op_arrow());
            String16::toInteger64(t_1.live(), &raw mut isOk)
        };
        if !isOk {
            {
                rt::temp!(t_2, string);
                string::ctor_0(t_2.p(), c"Invalid stack trace id".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        let mut debuggerId = V8DebuggerId::new();
        if StackTraceId::hasDebuggerId(inStackTraceId.op_arrow()) {
            {
                let mut t_3 = rt::room!(V8DebuggerId);
                rt::temp!(t_5, String16);
                rt::temp!(t_4, String16);
                StackTraceId::getDebuggerId(t_4.p(), inStackTraceId.op_arrow(), {
                    String16::ctor(t_5.p());
                    t_5.live()
                });
                V8DebuggerId::ctor(&raw mut t_3, t_4.live());
                debuggerId = t_3;
            }
        } else {
            debuggerId = V8Debugger::debuggerIdFor(
                (*this).m_debugger,
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
            );
        }
        if !V8DebuggerId::isValid(&raw const debuggerId) {
            {
                rt::temp!(t_6, string);
                string::ctor_0(t_6.p(), c"Invalid stack trace id".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_6.live());
            }
            return;
        }
        let mut v8StackTraceId = rt::room!(V8StackTraceId);
        V8StackTraceId::ctor_usize_pair_isize_isize(
            &raw mut v8StackTraceId,
            id as usize,
            V8DebuggerId::pair(&raw const debuggerId),
        );
        if V8StackTraceId::IsInvalid(&raw const v8StackTraceId) {
            {
                rt::temp!(t_7, string);
                string::ctor_0(t_7.p(), c"Invalid stack trace id".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_7.live());
            }
            return;
        }
        let mut stack = V8Debugger::stackTraceFor(
            (*this).m_debugger,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
            &raw const v8StackTraceId,
        );
        let _stack = rt::guard(&raw mut stack);
        if !stack.to_bool() {
            {
                rt::temp!(t_8, string);
                string::ctor_0(t_8.p(), c"Stack trace with given id is not found".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_8.live());
            }
            return;
        }
        __Cr_unique_ptr_StackTrace_d8333::op_assign(
            outStackTrace,
            &mut rt::scoped(AsyncStackTrace::buildInspectorObject(
                stack.op_arrow(),
                (*this).m_debugger,
                V8Debugger::maxAsyncCallChainDepth((*this).m_debugger),
            ))
            .0,
        );
        DispatchResponse::Success(ret);
    }

    pub unsafe fn isFunctionBlackboxed(
        this: *mut Self,
        scriptId: *const String16,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        let mut script = shared_ptr_V8DebuggerScript::new();
        let _script = rt::guard(&raw mut script);
        {
            let mut no_gc = rt::room!(DisallowGarbageCollectionScope);
            DisallowGarbageCollectionScope::ctor(&raw mut no_gc);
            let _no_gc = rt::guard(&raw mut no_gc);
            if !Self::getScriptById(this, scriptId, &raw const no_gc).is_null() {
                shared_ptr_V8DebuggerScript::op_assign(
                    &raw mut script,
                    *unordered_map_String16_4913::at(&raw mut (*this).m_scripts, scriptId),
                );
            }
        }
        if !script.to_bool() {
            // Unknown scripts are blackboxed.
            return true;
        }
        let scriptSourceURL: *const String16 = V8DebuggerScript::sourceURL(script.op_arrow());
        if (*this).m_blackboxPattern.to_bool()
            && !String16::isEmpty(scriptSourceURL)
            && V8Regex::match_((*this).m_blackboxPattern.op_arrow(), scriptSourceURL, 0, std::ptr::null_mut::<i32>())
                != -1
        {
            return true;
        }
        if (*this).m_skipAnonymousScripts && String16::isEmpty(scriptSourceURL) {
            return true;
        }
        if !unordered_set_String16::empty(&raw const (*this).m_blackboxedExecutionContexts) {
            let contextId = V8DebuggerScript::executionContextId(script.op_arrow());
            let mut inspected = V8InspectorImpl::getContext((*this).m_inspector, contextId);
            let _inspected = rt::guard(&raw mut inspected);
            if {
                let mut t_2 = rt::room!(V8DebuggerId);
                rt::temp!(t_1, String16);
                inspected.to_bool()
                    && unordered_set_String16::count(&raw const (*this).m_blackboxedExecutionContexts, {
                        V8DebuggerId::toString(t_1.p(), {
                            t_2 = InspectedContext::uniqueId(inspected.op_arrow());
                            &raw const t_2
                        });
                        t_1.live()
                    }) > 0
            } {
                return true;
            }
        }
        let itBlackboxedPositions =
            unordered_map_String16_vector_pair_i32_i32::find(&raw mut (*this).m_blackboxedPositions, scriptId);
        if op_eq___hash_map_iterator_e671_ref(
            itBlackboxedPositions,
            unordered_map_String16_vector_pair_i32_i32::end(&raw mut (*this).m_blackboxedPositions),
        ) {
            return false;
        }
        isWithinOneRange(&raw const (*itBlackboxedPositions.op_arrow()).second, start, end)
    }

    pub unsafe fn shouldBeSkipped(this: *mut Self, scriptId: *const String16, line: i32, column: i32) -> bool {
        if unordered_map_String16_vector_pair_i32_i32::empty(&raw const (*this).m_skipList) {
            return false;
        }
        let it = unordered_map_String16_vector_pair_i32_i32::find(&raw mut (*this).m_skipList, scriptId);
        if op_eq___hash_map_iterator_e671_ref(
            it,
            unordered_map_String16_vector_pair_i32_i32::end(&raw mut (*this).m_skipList),
        ) {
            return false;
        }
        let ranges: *const vector_pair_i32_i32 = &raw const (*it.op_arrow()).second;
        let location = make_pair_i32_ref_i32_ref(line, column);
        let itLowerBound = lower_bound_00fe(
            vector_pair_i32_i32::begin_const(ranges),
            vector_pair_i32_i32::end_const(ranges),
            &raw const location,
            Some(positionComparator_plain),
        );
        let mut shouldSkip: bool = false;
        let a_2 = vector_pair_i32_i32::end_const(ranges);
        if !op_eq___wrap_iter_const_pair_i32_i32_ptr_ref(itLowerBound, a_2) {
            // Skip lists are defined as pairs of locations that specify the
            // start and the end of ranges to skip: [ranges[0], ranges[1], ..], where
            // locations in [ranges[0], ranges[1]) should be skipped, i.e.
            // [(lineStart, columnStart), (lineEnd, columnEnd)).
            let isSameAsLowerBound = op_eq_i32_i32_i32_i32(location, *itLowerBound.op_deref());
            let a_4 = vector_pair_i32_i32::begin_const(ranges);
            let isUnevenIndex: bool = op_sub_const_pair_i32_i32_ptr(itLowerBound, a_4) % 2 != 0;
            shouldSkip = isSameAsLowerBound ^ isUnevenIndex;
        }
        shouldSkip
    }

    pub unsafe fn shouldEnterFunction(
        this: *mut Self,
        scriptId: *const String16,
        start: *const Location,
        end: *const Location,
    ) -> bool {
        let it = unordered_map_String16_vector_pair_i32_i32::find(&raw mut (*this).m_enterRanges, scriptId);
        !op_eq___hash_map_iterator_e671_ref(
            it,
            unordered_map_String16_vector_pair_i32_i32::end(&raw mut (*this).m_enterRanges),
        ) && isWithinOneRange(&raw const (*it.op_arrow()).second, start, end)
    }

    pub unsafe fn acceptsPause(this: *const Self, isOOMBreak: bool) -> bool {
        Self::enabled(this) && (isOOMBreak || !(*this).m_skipAllPauses)
    }

    pub unsafe fn setBreakpointImpl_String16_ref(
        this: *mut Self,
        breakpointId: *const String16,
        scriptId: *const String16,
        condition: *const String16,
        lineNumber: i32,
        columnNumber: i32,
    ) -> unique_ptr_Location {
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut script = shared_ptr_V8DebuggerScript::new();
        let _script = rt::guard(&raw mut script);
        {
            let mut no_gc = rt::room!(DisallowGarbageCollectionScope);
            DisallowGarbageCollectionScope::ctor(&raw mut no_gc);
            let _no_gc = rt::guard(&raw mut no_gc);
            if !Self::getScriptById(this, scriptId, &raw const no_gc).is_null() {
                shared_ptr_V8DebuggerScript::op_assign(
                    &raw mut script,
                    *unordered_map_String16_4913::at(&raw mut (*this).m_scripts, scriptId),
                );
            }
        }
        if !script.to_bool() || V8DebuggerScript::hadCompileError(script.op_arrow()) {
            return unique_ptr_Location::new_default_delete_Location_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut debuggerBreakpointId: i32 = 0;
        let mut location = rt::room!(Location);
        Location::ctor_i32(&raw mut location, lineNumber, columnNumber);
        let contextId = V8DebuggerScript::executionContextId(script.op_arrow());
        let mut inspected = V8InspectorImpl::getContext((*this).m_inspector, contextId);
        let _inspected = rt::guard(&raw mut inspected);
        if !inspected.to_bool() {
            return unique_ptr_Location::new_default_delete_Location_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        {
            let mut contextScope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut contextScope, InspectedContext::context(inspected.op_arrow()));
            let _contextScope = rt::guard(&raw mut contextScope);
            let mut tryCatch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut tryCatch, (*this).m_isolate);
            let _tryCatch = rt::guard(&raw mut tryCatch);
            if !V8DebuggerScript::setBreakpoint(
                script.op_arrow(),
                condition,
                &raw mut location,
                &raw mut debuggerBreakpointId,
            ) {
                return unique_ptr_Location::new_default_delete_Location_0_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                );
            }
        }
        String16::v8_inspector_op_assign_String16_ref_1bcf5(
            unordered_map_i32_String16::__Cr_op_index_i32_ref_5b452(
                &raw mut (*this).m_debuggerBreakpointIdToBreakpointId,
                &raw const debuggerBreakpointId,
            ),
            breakpointId,
        );
        vector_i32::__Cr_push_back_i32_ref_d2721(
            unordered_map_String16_vector_i32::op_index(
                &raw mut (*this).m_breakpointIdToDebuggerBreakpointIds,
                breakpointId,
            ),
            &raw const debuggerBreakpointId,
        );
        Location_LocationBuilder_6::build(Location_LocationBuilder_6::setColumnNumber(
            Location_LocationBuilder_2::setLineNumber(
                Location_LocationBuilder_0::setScriptId(
                    &mut rt::scoped(crate::gen_::src::inspector::protocol::Debugger::Location::create()).0,
                    scriptId,
                ),
                Location::GetLineNumber(&raw const location),
            ),
            Location::GetColumnNumber(&raw const location),
        ))
    }

    pub unsafe fn setBreakpointImpl(
        this: *mut Self,
        breakpointId: *const String16,
        function: Local_Function,
        condition: Local_String_,
    ) {
        let mut debuggerBreakpointId: i32 = 0;
        if !SetFunctionBreakpoint(function, condition, &raw mut debuggerBreakpointId) {
            return;
        }
        String16::v8_inspector_op_assign_String16_ref_1bcf5(
            unordered_map_i32_String16::__Cr_op_index_i32_ref_5b452(
                &raw mut (*this).m_debuggerBreakpointIdToBreakpointId,
                &raw const debuggerBreakpointId,
            ),
            breakpointId,
        );
        vector_i32::__Cr_push_back_i32_ref_d2721(
            unordered_map_String16_vector_i32::op_index(
                &raw mut (*this).m_breakpointIdToDebuggerBreakpointIds,
                breakpointId,
            ),
            &raw const debuggerBreakpointId,
        );
    }

    pub unsafe fn searchInContent(
        ret: *mut DispatchResponse,
        this: *mut Self,
        scriptId: *const String16,
        query: *const String16,
        optionalCaseSensitive: optional_bool,
        optionalIsRegex: optional_bool,
        results: *mut unique_ptr_vector_unique_ptr_SearchMatch,
    ) {
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut script = shared_ptr_V8DebuggerScript::new();
        let _script = rt::guard(&raw mut script);
        {
            let mut no_gc = rt::room!(DisallowGarbageCollectionScope);
            DisallowGarbageCollectionScope::ctor(&raw mut no_gc);
            let _no_gc = rt::guard(&raw mut no_gc);
            if !Self::getScriptById(this, scriptId, &raw const no_gc).is_null() {
                shared_ptr_V8DebuggerScript::op_assign(
                    &raw mut script,
                    *unordered_map_String16_4913::at(&raw mut (*this).m_scripts, scriptId),
                );
            }
        }
        if !script.to_bool() {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"No script for id: ".as_ptr(), {
                    String16::utf8(t_2.p(), scriptId);
                    t_2.live()
                });
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        {
            rt::temp!(t_4, String16);
            let mut t_5: bool = false;
            let mut t_6: bool = false;
            rt::temp!(t_3, __Cr_vector_unique_ptr_SearchMatch_c7530);
            rt::temp!(t_7, unique_ptr_vector_unique_ptr_SearchMatch);
            searchInTextByLinesImpl(
                t_3.p(),
                (*this).m_inspector,
                {
                    V8DebuggerScript::source(t_4.p(), script.op_arrow(), 0, (2147483647u32 * 2 + 1) as usize);
                    t_4.live()
                },
                query,
                optional_bool::value_or_bool_const(&raw const optionalCaseSensitive, &raw mut t_5),
                optional_bool::value_or_bool_const(&raw const optionalIsRegex, &raw mut t_6),
            );
            *t_7.p() = make_unique_daf0(t_3.live());
            unique_ptr_vector_unique_ptr_SearchMatch::op_assign(results, t_7.live())
        };
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setScriptSource(
        ret: *mut DispatchResponse,
        this: *mut Self,
        scriptId: *const String16,
        newContent: *const String16,
        dryRun: optional_bool,
        allowTopFrameEditing: optional_bool,
        newCallFrames: *mut __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100,
        stackChanged: *mut optional_bool,
        asyncStackTrace: *mut __Cr_unique_ptr_StackTrace_d8333,
        asyncStackTraceId: *mut __Cr_unique_ptr_StackTraceId_8b5b0,
        status: *mut String16,
        optOutCompileError: *mut unique_ptr_ExceptionDetails,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        {
            rt::temp!(t_2, string);
            string::ctor_0(
                t_2.p(),
                c"setScriptSource functionality no longer available".as_ptr(),
                rt::zeroed!(allocator_i8),
            );
            DispatchResponse::ServerError(ret, t_2.live());
        }
    }

    pub unsafe fn restartFrame(
        ret: *mut DispatchResponse,
        this: *mut Self,
        callFrameId: *const String16,
        mode: *mut optional_String16,
        newCallFrames: *mut __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100,
        asyncStackTrace: *mut __Cr_unique_ptr_StackTrace_d8333,
        asyncStackTraceId: *mut __Cr_unique_ptr_StackTraceId_8b5b0,
    ) {
        if !Self::isPaused(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotPaused.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        if !__optional_storage_base_String16::has_value(&raw const (*mode).base.base.base.base.base) {
            {
                rt::temp!(t_2, string);
                string::ctor_0(
                    t_2.p(),
                    c"Restarting frame without 'mode' not supported".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        if {
            rt::temp!(t_3, String16);
            String16::op_ne(optional_String16::value(mode), {
                String16::ctor_i8_ptr(t_3.p(), *StepInto.p());
                t_3.live()
            })
        } {
            {
                rt::temp!(t_4, string);
                string::ctor_0(t_4.p(), c"'StepInto' is the only valid mode".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::InvalidParams(ret, t_4.live());
            }
            return;
        }
        rt::large!(scope, InjectedScript_CallFrameScope);
        InjectedScript_CallFrameScope::ctor(scope, (*this).m_session, callFrameId);
        let _scope = rt::guard(scope);
        let mut response = rt::room!(DispatchResponse);
        InjectedScript_Scope::initialize(&raw mut response, scope as *mut InjectedScript_Scope);
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        let callFrameOrdinal = InjectedScript_CallFrameScope::frameOrdinal(scope) as i32;
        if !V8Debugger::restartFrame(
            (*this).m_debugger,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
            callFrameOrdinal,
        ) {
            {
                rt::temp!(t_5, string);
                string::ctor_0(t_5.p(), c"Restarting frame failed".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_5.live());
            }
            return;
        }
        unordered_map_String16_vector_pair_i32_i32::clear(&raw mut (*this).m_skipList);
        {
            rt::temp!(t_6, String16);
            V8InspectorSessionImpl::releaseObjectGroup_String16_ref((*this).m_session, {
                String16::ctor_i8_ptr(t_6.p(), kBacktraceObjectGroup.p() as *const i8);
                t_6.live()
            });
        }
        (*this).m_instrumentationFinished = true;
        V8Debugger::continueProgram(
            (*this).m_debugger,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
            false,
        );
        __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100::op_assign(
            newCallFrames,
            &mut rt::scoped(__Cr_make_unique_vector_unique_ptr_CallFrame_0_712_e3757()).0,
        );
        DispatchResponse::Success(ret);
    }

    pub unsafe fn getScriptSource(
        ret: *mut DispatchResponse,
        this: *mut Self,
        scriptId: *const String16,
        scriptSource: *mut String16,
        bytecode: *mut optional_Binary,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let mut script = shared_ptr_V8DebuggerScript::new();
        let _script = rt::guard(&raw mut script);
        {
            let mut no_gc = rt::room!(DisallowGarbageCollectionScope);
            DisallowGarbageCollectionScope::ctor(&raw mut no_gc);
            let _no_gc = rt::guard(&raw mut no_gc);
            if !Self::getScriptById(this, scriptId, &raw const no_gc).is_null() {
                shared_ptr_V8DebuggerScript::op_assign(
                    &raw mut script,
                    *unordered_map_String16_4913::at(&raw mut (*this).m_scripts, scriptId),
                );
            }
        }
        if !script.to_bool() {
            let cachedScriptIt = find_if_51a9(
                deque_CachedScript::begin(&raw mut (*this).m_cachedScripts),
                deque_CachedScript::end(&raw mut (*this).m_cachedScripts),
                V8DebuggerAgentImpl_getScriptSource_Lambda { scriptId },
            );
            if !op_eq___deque_iterator_CachedScript_11ce_ref(
                cachedScriptIt,
                deque_CachedScript::end(&raw mut (*this).m_cachedScripts),
            ) {
                String16::v8_inspector_op_assign_String16_ref_1bcf5(
                    scriptSource,
                    &raw const (*cachedScriptIt.op_arrow()).source,
                );
                optional_Binary::op_assign_Binary_0(
                    bytecode,
                    &mut rt::scoped(Binary::fromSpan(span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(
                        &raw mut (*cachedScriptIt.op_arrow()).bytecode,
                    )))
                    .0,
                );
                DispatchResponse::Success(ret);
                return;
            }
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"No script for id: ".as_ptr(), {
                    String16::utf8(t_3.p(), scriptId);
                    t_3.live()
                });
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        {
            rt::temp!(t_4, String16);
            V8DebuggerScript::source(t_4.p(), script.op_arrow(), 0, (2147483647u32 * 2 + 1) as usize);
            String16::v8_inspector_op_assign_String16_ref_3cee2(scriptSource, t_4.live())
        };
        let mut bytecode_bytes = vector_u8::new();
        let _bytecode_bytes = rt::guard(&raw mut bytecode_bytes);
        if {
            rt::temp!(t_5, Maybe_vector_u8);
            V8DebuggerScript::getWasmBytecode(t_5.p(), script.op_arrow(), kWasmBytecodeMaxLength);
            Maybe_vector_u8::MoveTo(t_5.live(), &raw mut bytecode_bytes)
        } {
            if vector_u8::empty(&raw const bytecode_bytes) {
                {
                    rt::temp!(t_6, string);
                    string::ctor_0(
                        t_6.p(),
                        kWasmBytecodeExceedsTransferLimit.p() as *const i8,
                        rt::zeroed!(allocator_i8),
                    );
                    DispatchResponse::ServerError(ret, t_6.live());
                }
                return;
            }
            optional_Binary::op_assign_Binary_0(
                bytecode,
                &mut rt::scoped(Binary::fromBytes(
                    &mut rt::scoped(vector_u8::new_vector_u8_ref(&raw mut bytecode_bytes)).0,
                ))
                .0,
            );
        }
        DispatchResponse::Success(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerAgentImpl_getScriptSource_Lambda {
    pub scriptId: *const String16,
}

impl V8DebuggerAgentImpl_getScriptSource_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, cachedScript: *const V8DebuggerAgentImpl_CachedScript) -> bool {
        String16::op_eq(&raw const (*cachedScript).scriptId, (*this).scriptId)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblyChunk {
    pub lines: vector_String16,
    pub lineOffsets: vector_i32,
}

impl rt::Destroy for DisassemblyChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisassemblyChunk) { DisassemblyChunk::dtor(this) }
}

impl DisassemblyChunk {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_i32::dtor(&raw mut (*this).lineOffsets);
        vector_String16::dtor(&raw mut (*this).lines);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { lines: vector_String16::new(), lineOffsets: vector_i32::new() } }

    #[inline]
    pub unsafe fn new_DisassemblyChunk_ref(other: *mut Self) -> Self {
        Self {
            lines: vector_String16::new_vector_String16_ref(&raw mut (*other).lines),
            lineOffsets: vector_i32::new_vector_i32_ref(&raw mut (*other).lineOffsets),
        }
    }

    #[inline]
    pub unsafe fn Reserve(this: *mut Self, size: usize) {
        vector_String16::reserve(&raw mut (*this).lines, size);
        vector_i32::reserve(&raw mut (*this).lineOffsets, size);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblyCollectorImpl_vtable {
    pub ReserveLineCount: unsafe fn(*mut DisassemblyCollectorImpl, usize),
    pub AddLine: unsafe fn(*mut DisassemblyCollectorImpl, *const i8, usize, u32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblyCollectorImpl {
    pub base: DisassemblyCollector,
    pub writing_chunk_index_: usize,
    pub reading_chunk_index_: usize,
    pub total_number_of_lines_: usize,
    pub chunks_: vector_DisassemblyChunk,
}

pub static DisassemblyCollectorImpl_VTABLE: rt::Const<(rt::VTable<DisassemblyCollectorImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DisassemblyCollectorImpl_vtable {
            ReserveLineCount: DisassemblyCollectorImpl::ReserveLineCount,
            AddLine: DisassemblyCollectorImpl::AddLine,
        },
    },));

impl DisassemblyCollectorImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_DisassemblyChunk::dtor(&raw mut (*this).chunks_); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: DisassemblyCollector::new(),
            writing_chunk_index_: 0,
            reading_chunk_index_: 0,
            total_number_of_lines_: 0,
            chunks_: vector_DisassemblyChunk::new(),
        };
        this.base.vptr = &raw const DisassemblyCollectorImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ReserveLineCount(this: *mut Self, count: usize) {
        if count == 0 {
            return;
        }
        let num_chunks: usize = count.wrapping_add(Self::kLinesPerChunk).wrapping_sub(1) / Self::kLinesPerChunk;
        vector_DisassemblyChunk::resize(&raw mut (*this).chunks_, num_chunks);
        for i in 0..num_chunks.wrapping_sub(1) {
            DisassemblyChunk::Reserve(
                vector_DisassemblyChunk::op_index(&raw mut (*this).chunks_, i),
                Self::kLinesPerChunk,
            );
        }
        let last: usize = num_chunks.wrapping_sub(1);
        let mut last_size: usize = count % Self::kLinesPerChunk;
        if last_size == 0 {
            last_size = Self::kLinesPerChunk;
        }
        DisassemblyChunk::Reserve(vector_DisassemblyChunk::op_index(&raw mut (*this).chunks_, last), last_size);
    }

    #[inline]
    pub unsafe fn AddLine(this: *mut Self, mut src: *const i8, mut length: usize, bytecode_offset: u32) {
        vector_String16::emplace_back_i8_ptr_ref_usize_ref(
            &raw mut (*vector_DisassemblyChunk::op_index(&raw mut (*this).chunks_, (*this).writing_chunk_index_)).lines,
            &raw mut src,
            &raw mut length,
        );
        vector_i32::__Cr_push_back_i32_ref_f0add(
            &raw mut (*vector_DisassemblyChunk::op_index(&raw mut (*this).chunks_, (*this).writing_chunk_index_))
                .lineOffsets,
            &mut (bytecode_offset as i32),
        );
        if vector_String16::size(
            &raw const (*vector_DisassemblyChunk::op_index(&raw mut (*this).chunks_, (*this).writing_chunk_index_))
                .lines,
        ) == Self::kLinesPerChunk
        {
            (*this).writing_chunk_index_ = (*this).writing_chunk_index_.wrapping_add(1);
        }
        (*this).total_number_of_lines_ = (*this).total_number_of_lines_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn total_number_of_lines(this: *mut Self) -> usize { (*this).total_number_of_lines_ }

    #[inline]
    pub unsafe fn HasNextChunk(this: *mut Self) -> bool {
        (*this).reading_chunk_index_ < vector_DisassemblyChunk::size(&raw const (*this).chunks_)
    }

    #[inline]
    pub unsafe fn NextChunk(ret: *mut DisassemblyChunk, this: *mut Self) {
        let v_1 = (*this).reading_chunk_index_;
        (*this).reading_chunk_index_ = v_1.wrapping_add(1);
        *ret = DisassemblyChunk::new_DisassemblyChunk_ref(vector_DisassemblyChunk::op_index(
            &raw mut (*this).chunks_,
            v_1,
        ));
    }

    // For a large Ritz module, the average is about 50 chars per line,
    // so (with 2-byte String16 chars) this should give approximately 20 MB
    // per chunk.
    pub const kLinesPerChunk: usize = 200_000;
}

impl V8DebuggerAgentImpl {
    pub unsafe fn disassembleWasmModule(
        ret: *mut DispatchResponse,
        this: *mut Self,
        in_scriptId: *const String16,
        out_streamId: *mut optional_String16,
        out_totalNumberOfLines: *mut i32,
        out_functionBodyOffsets: *mut unique_ptr_vector_i32,
        out_chunk: *mut unique_ptr_WasmDisassemblyChunk,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let mut script = shared_ptr_V8DebuggerScript::new();
        let _script = rt::guard(&raw mut script);
        {
            let mut no_gc = rt::room!(DisallowGarbageCollectionScope);
            DisallowGarbageCollectionScope::ctor(&raw mut no_gc);
            let _no_gc = rt::guard(&raw mut no_gc);
            if !Self::getScriptById(this, in_scriptId, &raw const no_gc).is_null() {
                shared_ptr_V8DebuggerScript::op_assign(
                    &raw mut script,
                    *unordered_map_String16_4913::at(&raw mut (*this).m_scripts, in_scriptId),
                );
            }
        }
        let mut collector = make_unique_DisassemblyCollectorImpl_0();
        let _collector = rt::guard(&raw mut collector);
        let mut functionBodyOffsets = vector_i32::new();
        let _functionBodyOffsets = rt::guard(&raw mut functionBodyOffsets);
        if script.to_bool() {
            if V8DebuggerScript::getLanguage(script.op_arrow()) != v8_debugger_script_language::WebAssembly {
                {
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"Script with id ".as_ptr(), {
                                String16::utf8(t_4.p(), in_scriptId);
                                t_4.live()
                            });
                            t_3.live()
                        },
                        c" is not WebAssembly".as_ptr(),
                    );
                    DispatchResponse::InvalidParams(ret, t_2.live());
                }
                return;
            }
            V8DebuggerScript::Disassemble(
                script.op_arrow(),
                collector.get() as *mut DisassemblyCollector,
                &raw mut functionBodyOffsets,
            );
        } else {
            let cachedScriptIt = find_if_f4b9(
                deque_CachedScript::begin(&raw mut (*this).m_cachedScripts),
                deque_CachedScript::end(&raw mut (*this).m_cachedScripts),
                V8DebuggerAgentImpl_disassembleWasmModule_Lambda { in_scriptId },
            );
            if op_eq___deque_iterator_CachedScript_11ce_ref(
                cachedScriptIt,
                deque_CachedScript::end(&raw mut (*this).m_cachedScripts),
            ) {
                {
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, string);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_5.p(), c"No script for id: ".as_ptr(), {
                        String16::utf8(t_6.p(), in_scriptId);
                        t_6.live()
                    });
                    DispatchResponse::InvalidParams(ret, t_5.live());
                }
                return;
            }
            Disassemble(
                VectorOf_vector_u8_ref(&raw mut (*cachedScriptIt.op_arrow()).bytecode).to_Vector_const_u8_u8(),
                collector.get() as *mut DisassemblyCollector,
                &raw mut functionBodyOffsets,
            );
        }
        *out_totalNumberOfLines = DisassemblyCollectorImpl::total_number_of_lines(collector.op_arrow()) as i32;
        unique_ptr_vector_i32::op_assign(
            out_functionBodyOffsets,
            &mut rt::scoped(make_unique_vector_i32_vector_i32_0(&raw mut functionBodyOffsets)).0,
        );
        let mut chunk = rt::room!(DisassemblyChunk);
        DisassemblyCollectorImpl::NextChunk(&raw mut chunk, collector.op_arrow());
        let _chunk = rt::guard(&raw mut chunk);
        unique_ptr_WasmDisassemblyChunk::op_assign(
            out_chunk,
            &mut rt::scoped(WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_6::build(
                WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_4::setLines(
                    WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_0::setBytecodeOffsets(
                        &mut rt::scoped(WasmDisassemblyChunk::create()).0,
                        make_unique_vector_i32_vector_i32_0(&raw mut chunk.lineOffsets),
                    ),
                    make_unique_vector_String16_8078(&raw mut chunk.lines),
                ),
            ))
            .0,
        );
        if DisassemblyCollectorImpl::HasNextChunk(collector.op_arrow()) {
            let mut streamId = rt::room!(String16);
            let v_7 = (*this).m_nextWasmDisassemblyStreamId;
            (*this).m_nextWasmDisassemblyStreamId = v_7.wrapping_add(1);
            String16::fromInteger_usize(&raw mut streamId, v_7);
            let _streamId = rt::guard(&raw mut streamId);
            optional_String16::__Cr_op_assign_String16_ref_0_String16_ref_444_0b2b8(out_streamId, &raw mut streamId);
            unique_ptr_DisassemblyCollectorImpl::op_assign(
                map_String16_0b86::op_index(&raw mut (*this).m_wasmDisassemblies, &raw const streamId),
                &raw mut collector,
            );
        }
        DispatchResponse::Success(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerAgentImpl_disassembleWasmModule_Lambda {
    pub in_scriptId: *const String16,
}

impl V8DebuggerAgentImpl_disassembleWasmModule_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, cachedScript: *const V8DebuggerAgentImpl_CachedScript) -> bool {
        String16::op_eq(&raw const (*cachedScript).scriptId, (*this).in_scriptId)
    }
}

impl V8DebuggerAgentImpl {
    pub unsafe fn nextWasmDisassemblyChunk(
        ret: *mut DispatchResponse,
        this: *mut Self,
        in_streamId: *const String16,
        out_chunk: *mut unique_ptr_WasmDisassemblyChunk,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let it = map_String16_0b86::find(&raw mut (*this).m_wasmDisassemblies, in_streamId);
        if op_eq___map_iterator_183c_ref(it, map_String16_0b86::end(&raw mut (*this).m_wasmDisassemblies)) {
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"No chunks available for stream ".as_ptr(), {
                    String16::utf8(t_3.p(), in_streamId);
                    t_3.live()
                });
                DispatchResponse::InvalidParams(ret, t_2.live());
            }
            return;
        }
        if DisassemblyCollectorImpl::HasNextChunk((*__map_iterator_183c::op_arrow(&raw const it)).second.op_arrow()) {
            let mut chunk = rt::room!(DisassemblyChunk);
            DisassemblyCollectorImpl::NextChunk(
                &raw mut chunk,
                (*__map_iterator_183c::op_arrow(&raw const it)).second.op_arrow(),
            );
            let _chunk = rt::guard(&raw mut chunk);
            unique_ptr_WasmDisassemblyChunk::op_assign(
                out_chunk,
                &mut rt::scoped(WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_6::build(
                    WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_4::setLines(
                        WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_0::setBytecodeOffsets(
                            &mut rt::scoped(WasmDisassemblyChunk::create()).0,
                            make_unique_vector_i32_vector_i32_0(&raw mut chunk.lineOffsets),
                        ),
                        make_unique_vector_String16_8078(&raw mut chunk.lines),
                    ),
                ))
                .0,
            );
        } else {
            unique_ptr_WasmDisassemblyChunk::op_assign(
                out_chunk,
                &mut rt::scoped(WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_6::build(
                    WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_4::setLines(
                        WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_0::setBytecodeOffsets(
                            &mut rt::scoped(WasmDisassemblyChunk::create()).0,
                            make_unique_vector_i32_0(),
                        ),
                        make_unique_vector_String16_0(),
                    ),
                ))
                .0,
            );
            map_String16_0b86::erase(&raw mut (*this).m_wasmDisassemblies, it);
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn getWasmBytecode(
        ret: *mut DispatchResponse,
        this: *mut Self,
        scriptId: *const String16,
        bytecode: *mut Binary,
    ) {
        if !Self::enabled(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let mut script = shared_ptr_V8DebuggerScript::new();
        let _script = rt::guard(&raw mut script);
        {
            let mut no_gc = rt::room!(DisallowGarbageCollectionScope);
            DisallowGarbageCollectionScope::ctor(&raw mut no_gc);
            let _no_gc = rt::guard(&raw mut no_gc);
            if !Self::getScriptById(this, scriptId, &raw const no_gc).is_null() {
                shared_ptr_V8DebuggerScript::op_assign(
                    &raw mut script,
                    *unordered_map_String16_4913::at(&raw mut (*this).m_scripts, scriptId),
                );
            }
        }
        if !script.to_bool() {
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"No script for id: ".as_ptr(), {
                    String16::utf8(t_3.p(), scriptId);
                    t_3.live()
                });
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        let mut bytes = vector_u8::new();
        let _bytes = rt::guard(&raw mut bytes);
        if {
            rt::temp!(t_4, Maybe_vector_u8);
            V8DebuggerScript::getWasmBytecode(t_4.p(), script.op_arrow(), kWasmBytecodeMaxLength);
            !Maybe_vector_u8::MoveTo(t_4.live(), &raw mut bytes)
        } {
            {
                rt::temp!(t_7, string);
                rt::temp!(t_6, string);
                rt::temp!(t_5, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_5.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_6.p(), c"Script with id ".as_ptr(), {
                            String16::utf8(t_7.p(), scriptId);
                            t_7.live()
                        });
                        t_6.live()
                    },
                    c" is not WebAssembly".as_ptr(),
                );
                DispatchResponse::ServerError(ret, t_5.live());
            }
            return;
        }
        if vector_u8::empty(&raw const bytes) {
            {
                rt::temp!(t_8, string);
                string::ctor_0(t_8.p(), kWasmBytecodeExceedsTransferLimit.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_8.live());
            }
            return;
        }
        Binary::protocol_op_assign_Binary_ref_60f47(
            bytecode,
            &mut rt::scoped(Binary::fromBytes(&mut rt::scoped(vector_u8::new_vector_u8_ref(&raw mut bytes)).0)).0,
        );
        DispatchResponse::Success(ret);
    }

    pub unsafe fn pushBreakDetails(
        this: *mut Self,
        breakReason: *const String16,
        mut breakAuxData: unique_ptr_DictionaryValue,
    ) {
        let _breakAuxData = rt::guard(&raw mut breakAuxData);
        {
            rt::temp!(t_1, pair_String16_5977);
            make_pair_String16_ref_a23f(t_1.p(), breakReason, &raw mut breakAuxData);
            vector_b469::push_back(&raw mut (*this).m_breakReason, t_1.live());
        }
    }

    pub unsafe fn popBreakDetails(this: *mut Self) {
        if vector_b469::empty(&raw const (*this).m_breakReason) {
            return;
        }
        vector_b469::pop_back(&raw mut (*this).m_breakReason);
    }

    pub unsafe fn clearBreakDetails(this: *mut Self) {
        let mut emptyBreakReason = vector_b469::new();
        let _emptyBreakReason = rt::guard(&raw mut emptyBreakReason);
        vector_b469::swap(&raw mut (*this).m_breakReason, &raw mut emptyBreakReason);
    }

    pub unsafe fn schedulePauseOnNextStatement(
        this: *mut Self,
        breakReason: *const String16,
        mut data: unique_ptr_DictionaryValue,
    ) {
        let _data = rt::guard(&raw mut data);
        if Self::isPaused(this) || !Self::acceptsPause(this, false) || !(*this).m_breakpointsActive {
            return;
        }
        if vector_b469::empty(&raw const (*this).m_breakReason) {
            V8Debugger::setPauseOnNextCall(
                (*this).m_debugger,
                true,
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
            );
        }
        Self::pushBreakDetails(this, breakReason, unique_ptr_DictionaryValue::new(&raw mut data));
    }

    pub unsafe fn cancelPauseOnNextStatement(this: *mut Self) {
        if Self::isPaused(this) || !Self::acceptsPause(this, false) || !(*this).m_breakpointsActive {
            return;
        }
        if vector_b469::size(&raw const (*this).m_breakReason) == 1 {
            V8Debugger::setPauseOnNextCall(
                (*this).m_debugger,
                false,
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
            );
        }
        Self::popBreakDetails(this);
    }

    pub unsafe fn pause(ret: *mut DispatchResponse, this: *mut Self) {
        if !Self::enabled(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        if V8Debugger::isInInstrumentationPause((*this).m_debugger) {
            // If we are inside an instrumentation pause, remember the pause request
            // so that we can enter the requested pause once we are done
            // with the instrumentation.
            V8Debugger::requestPauseAfterInstrumentation((*this).m_debugger);
        } else if Self::isPaused(this) {
            // Ignore the pause request if we are already paused.
            DispatchResponse::Success(ret);
            return;
        } else if V8Debugger::canBreakProgram((*this).m_debugger) {
            V8Debugger::interruptAndBreak(
                (*this).m_debugger,
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
            );
        } else {
            {
                rt::temp!(t_2, String16);
                String16::ctor_i8_ptr(t_2.p(), *ReasonEnum_Other_deda9.p());
                Self::pushBreakDetails(
                    this,
                    t_2.live(),
                    unique_ptr_DictionaryValue::new_default_delete_DictionaryValue_0_mutrtcvoid(std::ptr::null_mut::<
                        rt::c_void,
                    >(
                    )),
                );
            }
            V8Debugger::setPauseOnNextCall(
                (*this).m_debugger,
                true,
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
            );
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn resume(ret: *mut DispatchResponse, this: *mut Self, terminateOnResume: optional_bool) {
        if !Self::isPaused(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotPaused.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        if optional_bool::value_or_bool_const(&raw const terminateOnResume, &mut false)
            && V8InspectorSessionImpl::clientTrustLevel((*this).m_session) as i32 != V8Inspector::kFullyTrusted as i32
        {
            {
                rt::temp!(t_2, string);
                string::ctor_0(
                    t_2.p(),
                    c"`terminateOnResume` is not allowed for untrusted clients".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        unordered_map_String16_vector_pair_i32_i32::clear(&raw mut (*this).m_skipList);
        {
            rt::temp!(t_3, String16);
            V8InspectorSessionImpl::releaseObjectGroup_String16_ref((*this).m_session, {
                String16::ctor_i8_ptr(t_3.p(), kBacktraceObjectGroup.p() as *const i8);
                t_3.live()
            });
        }
        (*this).m_instrumentationFinished = true;
        V8Debugger::continueProgram(
            (*this).m_debugger,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
            optional_bool::value_or_bool_const(&raw const terminateOnResume, &mut false),
        );
        DispatchResponse::Success(ret);
    }

    pub unsafe fn stepOver(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut inSkipList: unique_ptr_vector_unique_ptr_LocationRange,
        mut inEnterRanges: unique_ptr_vector_unique_ptr_LocationRange,
    ) {
        let _inSkipList = rt::guard(&raw mut inSkipList);
        let _inEnterRanges = rt::guard(&raw mut inEnterRanges);
        if !Self::isPaused(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotPaused.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        // Only update the lists once both are valid.
        let mut skipList = unordered_map_String16_vector_pair_i32_i32::new();
        let _skipList = rt::guard(&raw mut skipList);
        let mut enterRanges = unordered_map_String16_vector_pair_i32_i32::new();
        let _enterRanges = rt::guard(&raw mut enterRanges);
        if inSkipList.to_bool() {
            Self::processLocationRanges(ret, this, inSkipList.op_deref_5940(), &raw mut skipList);
            let _res = rt::guard(ret);
            if DispatchResponse::IsError(ret) {
                _res.forget();
                return;
            }
        }
        if inEnterRanges.to_bool() {
            Self::processLocationRanges(ret, this, inEnterRanges.op_deref_5940(), &raw mut enterRanges);
            let _res_2 = rt::guard(ret);
            if DispatchResponse::IsError(ret) {
                _res_2.forget();
                return;
            }
        }
        unordered_map_String16_vector_pair_i32_i32::op_assign(&raw mut (*this).m_skipList, &raw mut skipList);
        unordered_map_String16_vector_pair_i32_i32::op_assign(&raw mut (*this).m_enterRanges, &raw mut enterRanges);
        {
            rt::temp!(t_2, String16);
            V8InspectorSessionImpl::releaseObjectGroup_String16_ref((*this).m_session, {
                String16::ctor_i8_ptr(t_2.p(), kBacktraceObjectGroup.p() as *const i8);
                t_2.live()
            });
        }
        (*this).m_instrumentationFinished = true;
        V8Debugger::stepOverStatement(
            (*this).m_debugger,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
            !unordered_map_String16_vector_pair_i32_i32::empty(&raw const (*this).m_enterRanges),
        );
        DispatchResponse::Success(ret);
    }

    pub unsafe fn stepInto(
        ret: *mut DispatchResponse,
        this: *mut Self,
        inBreakOnAsyncCall: optional_bool,
        mut inSkipList: unique_ptr_vector_unique_ptr_LocationRange,
    ) {
        let _inSkipList = rt::guard(&raw mut inSkipList);
        if !Self::isPaused(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotPaused.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        if inSkipList.to_bool() {
            Self::processLocationRanges(ret, this, inSkipList.op_deref_5940(), &raw mut (*this).m_skipList);
            let _res = rt::guard(ret);
            if DispatchResponse::IsError(ret) {
                _res.forget();
                return;
            }
        } else {
            unordered_map_String16_vector_pair_i32_i32::clear(&raw mut (*this).m_skipList);
        }
        {
            rt::temp!(t_2, String16);
            V8InspectorSessionImpl::releaseObjectGroup_String16_ref((*this).m_session, {
                String16::ctor_i8_ptr(t_2.p(), kBacktraceObjectGroup.p() as *const i8);
                t_2.live()
            });
        }
        (*this).m_instrumentationFinished = true;
        V8Debugger::stepIntoStatement(
            (*this).m_debugger,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
            optional_bool::value_or_bool_const(&raw const inBreakOnAsyncCall, &mut false),
        );
        DispatchResponse::Success(ret);
    }

    pub unsafe fn stepOut(ret: *mut DispatchResponse, this: *mut Self) {
        if !Self::isPaused(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotPaused.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        unordered_map_String16_vector_pair_i32_i32::clear(&raw mut (*this).m_skipList);
        {
            rt::temp!(t_2, String16);
            V8InspectorSessionImpl::releaseObjectGroup_String16_ref((*this).m_session, {
                String16::ctor_i8_ptr(t_2.p(), kBacktraceObjectGroup.p() as *const i8);
                t_2.live()
            });
        }
        (*this).m_instrumentationFinished = true;
        V8Debugger::stepOutOfFunction((*this).m_debugger, V8InspectorSessionImpl::contextGroupId((*this).m_session));
        DispatchResponse::Success(ret);
    }

    pub unsafe fn pauseOnAsyncCall(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut inParentStackTraceId: __Cr_unique_ptr_StackTraceId_8b5b0,
    ) {
        let _inParentStackTraceId = rt::guard(&raw mut inParentStackTraceId);
        // Deprecated, just return OK.
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setPauseOnExceptions(ret: *mut DispatchResponse, this: *mut Self, stringPauseState: *const String16) {
        if !Self::enabled(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let mut pauseState: ExceptionBreakState = 0;
        if {
            rt::temp!(t_2, String16);
            String16::ctor_i8_ptr(t_2.p(), c"none".as_ptr());
            String16::op_eq(stringPauseState, t_2.live())
        } {
            pauseState = NoBreakOnException;
        } else if {
            rt::temp!(t_3, String16);
            String16::ctor_i8_ptr(t_3.p(), c"all".as_ptr());
            String16::op_eq(stringPauseState, t_3.live())
        } {
            pauseState = BreakOnAnyException;
        } else if {
            rt::temp!(t_4, String16);
            String16::ctor_i8_ptr(t_4.p(), c"caught".as_ptr());
            String16::op_eq(stringPauseState, t_4.live())
        } {
            pauseState = BreakOnCaughtException;
        } else if {
            rt::temp!(t_5, String16);
            String16::ctor_i8_ptr(t_5.p(), c"uncaught".as_ptr());
            String16::op_eq(stringPauseState, t_5.live())
        } {
            pauseState = BreakOnUncaughtException;
        } else {
            {
                rt::temp!(t_7, string);
                rt::temp!(t_6, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_6.p(), c"Unknown pause on exceptions mode: ".as_ptr(), {
                    String16::utf8(t_7.p(), stringPauseState);
                    t_7.live()
                });
                DispatchResponse::ServerError(ret, t_6.live());
            }
            return;
        }
        Self::setPauseOnExceptionsImpl(this, pauseState as i32);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setPauseOnExceptionsImpl(this: *mut Self, pauseState: i32) {
        // TODO(dgozman): this changes the global state and forces all context groups
        // to pause. We should make this flag be per-context-group.
        V8Debugger::setPauseOnExceptionsState((*this).m_debugger, pauseState as ExceptionBreakState);
        {
            rt::temp!(t_1, String16);
            DictionaryValue::setInteger(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), pauseOnExceptionsState.p() as *const i8);
                    t_1.live()
                },
                pauseState,
            );
        }
    }

    pub unsafe fn evaluateOnCallFrame(
        ret: *mut DispatchResponse,
        this: *mut Self,
        callFrameId: *const String16,
        expression: *const String16,
        objectGroup: *mut optional_String16,
        includeCommandLineAPI: optional_bool,
        silent: optional_bool,
        returnByValue: optional_bool,
        generatePreview: optional_bool,
        throwOnSideEffect: optional_bool,
        mut timeout: optional_f64,
        mut scopeNumber: optional_i32,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
        exceptionDetails: *mut unique_ptr_ExceptionDetails,
    ) {
        if !Self::isPaused(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotPaused.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        rt::large!(scope, InjectedScript_CallFrameScope);
        InjectedScript_CallFrameScope::ctor(scope, (*this).m_session, callFrameId);
        let _scope = rt::guard(scope);
        let mut response = rt::room!(DispatchResponse);
        InjectedScript_Scope::initialize(&raw mut response, scope as *mut InjectedScript_Scope);
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        if optional_bool::value_or_bool_const(&raw const includeCommandLineAPI, &mut false) {
            InjectedScript_Scope::installCommandLineAPI(scope as *mut InjectedScript_Scope);
            if TryCatch::HasCaught(InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope)) {
                {
                    rt::temp!(t_2, string);
                    string::ctor_0(t_2.p(), c"Failed to install command line API".as_ptr(), rt::zeroed!(allocator_i8));
                    DispatchResponse::ServerError(ret, t_2.live());
                }
                return;
            }
        }
        if optional_bool::value_or_bool_const(&raw const silent, &mut false) {
            InjectedScript_Scope::ignoreExceptionsAndMuteConsole(scope as *mut InjectedScript_Scope);
        }
        let frameOrdinal = InjectedScript_CallFrameScope::frameOrdinal(scope) as i32;
        let mut it = StackTraceIterator::Create((*this).m_isolate, frameOrdinal);
        let _it = rt::guard(&raw mut it);
        let this_3 = it.op_arrow() as *const StackTraceIterator;
        if DebugStackTraceIterator::Done(this_3 as *const DebugStackTraceIterator) {
            {
                rt::temp!(t_4, string);
                string::ctor_0(t_4.p(), c"Could not find call frame with given id".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_4.live());
            }
            return;
        }
        if scopeNumber.base.base.base.base.base.__Cr_has_value_const_aec2f() {
            let this_5 = it.op_arrow() as *const StackTraceIterator;
            let mut scopeIterator: unique_ptr_ScopeIterator =
                DebugStackTraceIterator::GetScopeIterator(this_5 as *const DebugStackTraceIterator);
            let _scopeIterator = rt::guard(&raw mut scopeIterator);
            let mut number = *optional_i32::value(&raw mut scopeNumber);
            while !{
                let this_6 = scopeIterator.op_arrow();
                ((**(this_6 as *const *const ScopeIterator_vtable)).Done)(this_6)
            } && number > 0
            {
                number = number.wrapping_sub(1);
                let this_7 = scopeIterator.op_arrow();
                ((**(this_7 as *const *const ScopeIterator_vtable)).Advance)(this_7);
            }
            if number != 0 || {
                let this_8 = scopeIterator.op_arrow();
                ((**(this_8 as *const *const ScopeIterator_vtable)).Done)(this_8)
            } {
                {
                    rt::temp!(t_9, string);
                    string::ctor_0(
                        t_9.p(),
                        c"Could not find scope with given number".as_ptr(),
                        rt::zeroed!(allocator_i8),
                    );
                    DispatchResponse::ServerError(ret, t_9.live());
                }
                return;
            }
        }
        let mut maybeResultValue = MaybeLocal_Value::new();
        {
            let mut evaluateScope = rt::room!(V8InspectorImpl_EvaluateScope);
            V8InspectorImpl_EvaluateScope::ctor(&raw mut evaluateScope, scope as *const InjectedScript_Scope);
            let _evaluateScope = rt::guard(&raw mut evaluateScope);
            if timeout.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t_10, DispatchResponse);
                    V8InspectorImpl_EvaluateScope::setTimeout(
                        t_10.p(),
                        &raw mut evaluateScope,
                        *optional_f64::__Cr_value_e1b60(&raw mut timeout) / 1000.0,
                    );
                    DispatchResponse::op_assign(&raw mut response, t_10.live())
                };
                if !DispatchResponse::IsSuccess(&raw const response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
                    return;
                }
            }
            let mut t_12: bool = false;
            let mut t_13: i32 = 0;
            let this_11 = it.op_arrow();
            maybeResultValue = DebugStackTraceIterator::Evaluate(
                this_11 as *mut DebugStackTraceIterator,
                toV8String((*this).m_isolate, expression),
                optional_bool::value_or_bool_const(&raw const throwOnSideEffect, &raw mut t_12),
                optional_i32::value_or_i32_const(&raw const scopeNumber, &raw mut t_13),
            );
        }
        // Re-initialize after running client's code, as it could have destroyed
        // context or session.
        {
            rt::temp!(t_14, DispatchResponse);
            InjectedScript_Scope::initialize(t_14.p(), scope as *mut InjectedScript_Scope);
            DispatchResponse::op_assign(&raw mut response, t_14.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        let mut wrapOptions = rt::room!(WrapOptions);
        if optional_bool::value_or_bool_const(&raw const generatePreview, &mut false) {
            WrapOptions::ctor(
                &raw mut wrapOptions,
                &mut rt::scoped(WrapOptions {
                    mode: wrap_mode::kPreview,
                    serializationOptions: WrapSerializationOptions {
                        maxDepth: kMaxInt,
                        additionalParameters: Global_Object::new(),
                    },
                })
                .0,
            );
        } else {
            WrapOptions::ctor(
                &raw mut wrapOptions,
                &mut rt::scoped(WrapOptions {
                    mode: wrap_mode::kIdOnly,
                    serializationOptions: WrapSerializationOptions {
                        maxDepth: kMaxInt,
                        additionalParameters: Global_Object::new(),
                    },
                })
                .0,
            );
        }
        let _wrapOptions = rt::guard(&raw mut wrapOptions);
        if optional_bool::value_or_bool_const(&raw const returnByValue, &mut false) {
            {
                rt::temp!(t_16, WrapOptions);
                rt::temp!(t_15, WrapOptions);
                WrapOptions::ctor(t_15.p(), {
                    *t_16.p() = WrapOptions {
                        mode: wrap_mode::kJson,
                        serializationOptions: WrapSerializationOptions {
                            maxDepth: kMaxInt,
                            additionalParameters: Global_Object::new(),
                        },
                    };
                    t_16.live()
                });
                WrapOptions::op_assign(&raw mut wrapOptions, t_15.live())
            };
        }
        {
            rt::temp!(t_17, String16);
            InjectedScript::wrapEvaluateResult(
                ret,
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                maybeResultValue,
                InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope),
                {
                    optional_String16::value_or_i8_array_ref(
                        t_17.p(),
                        objectGroup,
                        rt::EMPTY.as_ptr() as *const [i8; 1],
                    );
                    t_17.live()
                },
                &raw const wrapOptions,
                optional_bool::value_or_bool_const(&raw const throwOnSideEffect, &mut false),
                result,
                exceptionDetails,
            );
        }
    }

    pub unsafe fn setVariableValue(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut scopeNumber: i32,
        variableName: *const String16,
        mut newValueArgument: unique_ptr_CallArgument,
        callFrameId: *const String16,
    ) {
        let _newValueArgument = rt::guard(&raw mut newValueArgument);
        if !Self::enabled(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        if !Self::isPaused(this) {
            {
                rt::temp!(t_2, string);
                string::ctor_0(t_2.p(), kDebuggerNotPaused.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        rt::large!(scope, InjectedScript_CallFrameScope);
        InjectedScript_CallFrameScope::ctor(scope, (*this).m_session, callFrameId);
        let _scope = rt::guard(scope);
        let mut response = rt::room!(DispatchResponse);
        InjectedScript_Scope::initialize(&raw mut response, scope as *mut InjectedScript_Scope);
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        let mut newValue = Local_Value::new();
        {
            rt::temp!(t_3, DispatchResponse);
            InjectedScript::resolveCallArgument(
                t_3.p(),
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                newValueArgument.get(),
                &raw mut newValue,
            );
            DispatchResponse::op_assign(&raw mut response, t_3.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        let frameOrdinal = InjectedScript_CallFrameScope::frameOrdinal(scope) as i32;
        let mut it = StackTraceIterator::Create((*this).m_isolate, frameOrdinal);
        let _it = rt::guard(&raw mut it);
        let this_4 = it.op_arrow() as *const StackTraceIterator;
        if DebugStackTraceIterator::Done(this_4 as *const DebugStackTraceIterator) {
            {
                rt::temp!(t_5, string);
                string::ctor_0(t_5.p(), c"Could not find call frame with given id".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_5.live());
            }
            return;
        }
        let this_6 = it.op_arrow() as *const StackTraceIterator;
        let mut scopeIterator: unique_ptr_ScopeIterator =
            DebugStackTraceIterator::GetScopeIterator(this_6 as *const DebugStackTraceIterator);
        let _scopeIterator = rt::guard(&raw mut scopeIterator);
        while !{
            let this_7 = scopeIterator.op_arrow();
            ((**(this_7 as *const *const ScopeIterator_vtable)).Done)(this_7)
        } && scopeNumber > 0
        {
            scopeNumber = scopeNumber.wrapping_sub(1);
            let this_8 = scopeIterator.op_arrow();
            ((**(this_8 as *const *const ScopeIterator_vtable)).Advance)(this_8);
        }
        if scopeNumber != 0 || {
            let this_9 = scopeIterator.op_arrow();
            ((**(this_9 as *const *const ScopeIterator_vtable)).Done)(this_9)
        } {
            {
                rt::temp!(t_10, string);
                string::ctor_0(t_10.p(), c"Could not find scope with given number".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_10.live());
            }
            return;
        }
        let this_11 = scopeIterator.op_arrow();
        if !((**(this_11 as *const *const ScopeIterator_vtable)).SetVariableValue)(
            this_11,
            rt::same_bytes(toV8String((*this).m_isolate, variableName)),
            rt::same_bytes(newValue),
        ) || TryCatch::HasCaught(InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope))
        {
            DispatchResponse::InternalError(ret);
            return;
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setReturnValue(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut protocolNewValue: unique_ptr_CallArgument,
    ) {
        let _protocolNewValue = rt::guard(&raw mut protocolNewValue);
        if !Self::enabled(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        if !Self::isPaused(this) {
            {
                rt::temp!(t_2, string);
                string::ctor_0(t_2.p(), kDebuggerNotPaused.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        let _handleScope = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut iterator = StackTraceIterator::Create((*this).m_isolate, 0);
        let _iterator = rt::guard(&raw mut iterator);
        let this_3 = iterator.op_arrow() as *const StackTraceIterator;
        if DebugStackTraceIterator::Done(this_3 as *const DebugStackTraceIterator) {
            {
                rt::temp!(t_4, string);
                string::ctor_0(t_4.p(), c"Could not find top call frame".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_4.live());
            }
            return;
        }
        let this_5 = iterator.op_arrow() as *const StackTraceIterator;
        if DebugStackTraceIterator::GetReturnValue(this_5 as *const DebugStackTraceIterator).base.base.IsEmpty() {
            {
                rt::temp!(t_6, string);
                string::ctor_0(
                    t_6.p(),
                    c"Could not update return value at non-return position".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::ServerError(ret, t_6.live());
            }
            return;
        }
        rt::large!(scope, InjectedScript_ContextScope);
        InjectedScript_ContextScope::ctor(scope, (*this).m_session, {
            let this_7 = iterator.op_arrow() as *const StackTraceIterator;
            DebugStackTraceIterator::GetContextId(this_7 as *const DebugStackTraceIterator)
        });
        let _scope = rt::guard(scope);
        let mut response = rt::room!(DispatchResponse);
        InjectedScript_Scope::initialize(&raw mut response, scope as *mut InjectedScript_Scope);
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        let mut newValue = Local_Value::new();
        {
            rt::temp!(t_8, DispatchResponse);
            InjectedScript::resolveCallArgument(
                t_8.p(),
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                protocolNewValue.get(),
                &raw mut newValue,
            );
            DispatchResponse::op_assign(&raw mut response, t_8.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        SetReturnValue((*this).m_isolate, newValue);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setAsyncCallStackDepth(ret: *mut DispatchResponse, this: *mut Self, depth: i32) {
        if !Self::enabled(this) && !V8RuntimeAgentImpl::enabled(V8InspectorSessionImpl::runtimeAgent((*this).m_session))
        {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), kDebuggerNotEnabled.p() as *const i8, rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        {
            rt::temp!(t_2, String16);
            DictionaryValue::setInteger(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_2.p(), asyncCallStackDepth_.p() as *const i8);
                    t_2.live()
                },
                depth,
            );
        }
        V8Debugger::setAsyncCallStackDepth((*this).m_debugger, this, depth);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setBlackboxPatterns(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut patterns: unique_ptr_vector_String16,
        skipAnonymous: optional_bool,
    ) {
        let _patterns = rt::guard(&raw mut patterns);
        (*this).m_skipAnonymousScripts = optional_bool::value_or_bool_const(&raw const skipAnonymous, &mut false);
        {
            rt::temp!(t_1, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), skipAnonymousScripts.p() as *const i8);
                    t_1.live()
                },
                (*this).m_skipAnonymousScripts,
            );
        }
        if vector_String16::empty(patterns.op_arrow()) {
            unique_ptr_V8Regex::op_assign(&raw mut (*this).m_blackboxPattern, std::ptr::null_mut::<rt::c_void>());
            Self::resetBlackboxedStateCache(this);
            {
                rt::temp!(t_2, String16);
                DictionaryValue::remove((*this).m_state, {
                    String16::ctor_i8_ptr(t_2.p(), blackboxPattern_.p() as *const i8);
                    t_2.live()
                });
            }
            DispatchResponse::Success(ret);
            return;
        }
        let mut patternBuilder = rt::room!(String16Builder);
        String16Builder::ctor(&raw mut patternBuilder);
        let _patternBuilder = rt::guard(&raw mut patternBuilder);
        String16Builder::append(&raw mut patternBuilder, b'(' as i8);
        let mut i: usize = 0;
        while i < vector_String16::size(patterns.op_arrow()).wrapping_sub(1) {
            String16Builder::append_String16_ref(
                &raw mut patternBuilder,
                vector_String16::op_index(patterns.op_deref_vector_String16_ptr_0(), i),
            );
            {
                rt::temp!(t_3, String16);
                String16::ctor_i8_ptr(t_3.p(), c"|".as_ptr());
                String16Builder::append_String16_ref(&raw mut patternBuilder, t_3.live());
            }
            i = i.wrapping_add(1);
        }
        String16Builder::append_String16_ref(&raw mut patternBuilder, vector_String16::back(patterns.op_arrow()));
        String16Builder::append(&raw mut patternBuilder, b')' as i8);
        let mut pattern = rt::room!(String16);
        String16Builder::toString(&raw mut pattern, &raw mut patternBuilder);
        let _pattern = rt::guard(&raw mut pattern);
        let mut response = rt::room!(DispatchResponse);
        Self::setBlackboxPattern(&raw mut response, this, &raw const pattern);
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        Self::resetBlackboxedStateCache(this);
        {
            rt::temp!(t_4, String16);
            DictionaryValue::setString(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_4.p(), blackboxPattern_.p() as *const i8);
                    t_4.live()
                },
                &raw const pattern,
            );
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setBlackboxExecutionContexts(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mut uniqueIds: unique_ptr_vector_String16,
    ) {
        let _uniqueIds = rt::guard(&raw mut uniqueIds);
        unordered_set_String16::clear(&raw mut (*this).m_blackboxedExecutionContexts);
        let range_1: *mut vector_String16 = uniqueIds.op_deref_vector_String16_ptr_0();
        for uniqueId in rt::each(vector_String16::begin(range_1).__i_, vector_String16::end(range_1).__i_) {
            unordered_set_String16::insert(&raw mut (*this).m_blackboxedExecutionContexts, uniqueId);
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setBlackboxPattern(ret: *mut DispatchResponse, this: *mut Self, pattern: *const String16) {
        let p_1 = rt::operator_new(size_of::<V8Regex>()) as *mut V8Regex;
        V8Regex::ctor(p_1, (*this).m_inspector, pattern, true, false);
        let mut regex = unique_ptr_V8Regex::new_default_delete_V8Regex_0_V8Regex_ptr(p_1);
        let _regex = rt::guard(&raw mut regex);
        if !V8Regex::isValid(regex.op_arrow()) {
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"Pattern parser error: ".as_ptr(), {
                    String16::utf8(t_3.p(), V8Regex::errorMessage(regex.op_arrow()));
                    t_3.live()
                });
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        unique_ptr_V8Regex::op_assign_unique_ptr_V8Regex_ref(&raw mut (*this).m_blackboxPattern, &raw mut regex);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn resetBlackboxedStateCache(this: *mut Self) {
        let mut begin_1 = unordered_map_String16_4913::begin(&raw mut (*this).m_scripts);
        let end_1 = unordered_map_String16_4913::end(&raw mut (*this).m_scripts);
        while !op_eq___hash_map_iterator_b1e8_ref(begin_1, end_1) {
            let it: *const pair_const_String16_041c = begin_1.op_deref();
            V8DebuggerScript::resetBlackboxedStateCache((*it).second.op_arrow());
            __hash_map_iterator_b1e8::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn setBlackboxedRanges(
        ret: *mut DispatchResponse,
        this: *mut Self,
        scriptId: *const String16,
        mut inPositions: unique_ptr_vector_unique_ptr_ScriptPosition,
    ) {
        let _inPositions = rt::guard(&raw mut inPositions);
        let mut script = shared_ptr_V8DebuggerScript::new();
        let _script = rt::guard(&raw mut script);
        {
            let mut no_gc = rt::room!(DisallowGarbageCollectionScope);
            DisallowGarbageCollectionScope::ctor(&raw mut no_gc);
            let _no_gc = rt::guard(&raw mut no_gc);
            if !Self::getScriptById(this, scriptId, &raw const no_gc).is_null() {
                shared_ptr_V8DebuggerScript::op_assign(
                    &raw mut script,
                    *unordered_map_String16_4913::at(&raw mut (*this).m_scripts, scriptId),
                );
            }
        }
        if !script.to_bool() {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"No script with passed id.".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        if vector_unique_ptr_ScriptPosition::empty(inPositions.op_arrow()) {
            unordered_map_String16_vector_pair_i32_i32::erase(&raw mut (*this).m_blackboxedPositions, scriptId);
            V8DebuggerScript::resetBlackboxedStateCache(script.op_arrow());
            DispatchResponse::Success(ret);
            return;
        }
        let mut positions = vector_pair_i32_i32::new();
        let _positions = rt::guard(&raw mut positions);
        vector_pair_i32_i32::reserve(
            &raw mut positions,
            vector_unique_ptr_ScriptPosition::size(inPositions.op_arrow()),
        );
        let range_1: *mut vector_unique_ptr_ScriptPosition = inPositions.op_deref_995e();
        for position in rt::each(
            vector_unique_ptr_ScriptPosition::begin(range_1).__i_,
            vector_unique_ptr_ScriptPosition::end(range_1).__i_,
        ) {
            isValidPosition(ret, (*position).get());
            let _res = rt::guard(ret);
            if DispatchResponse::IsError(ret) {
                _res.forget();
                return;
            }
            vector_pair_i32_i32::push_back(
                &raw mut positions,
                &mut make_pair_i32_i32(
                    ScriptPosition::getLineNumber((*position).op_arrow()),
                    ScriptPosition::getColumnNumber((*position).op_arrow()),
                ),
            );
        }
        let mut res = rt::room!(DispatchResponse);
        isValidRangeOfPositions(&raw mut res, &raw const positions);
        let _res_2 = rt::guard(&raw mut res);
        if DispatchResponse::IsError(&raw const res) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut res);
            return;
        }
        vector_pair_i32_i32::op_assign(
            unordered_map_String16_vector_pair_i32_i32::op_index(&raw mut (*this).m_blackboxedPositions, scriptId),
            &raw const positions,
        );
        V8DebuggerScript::resetBlackboxedStateCache(script.op_arrow());
        DispatchResponse::Success(ret);
    }

    pub unsafe fn currentCallFrames(
        ret: *mut DispatchResponse,
        this: *mut Self,
        result: *mut __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100,
    ) {
        if !Self::isPaused(this) {
            __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100::op_assign(
                result,
                &mut rt::scoped(__Cr_make_unique_vector_unique_ptr_CallFrame_0_712_e3757()).0,
            );
            DispatchResponse::Success(ret);
            return;
        }
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100::op_assign(
            result,
            &mut rt::scoped(__Cr_make_unique_vector_unique_ptr_CallFrame_0_712_e3757()).0,
        );
        let mut iterator = StackTraceIterator::Create((*this).m_isolate, 0);
        let _iterator = rt::guard(&raw mut iterator);
        let mut frameOrdinal: i32 = 0;
        while !{
            let this_1 = iterator.op_arrow() as *const StackTraceIterator;
            DebugStackTraceIterator::Done(this_1 as *const DebugStackTraceIterator)
        } {
            {
                let this_2 = iterator.op_arrow() as *const StackTraceIterator;
                let contextId: i32 = DebugStackTraceIterator::GetContextId(this_2 as *const DebugStackTraceIterator);
                let mut injectedScript = shared_ptr_InjectedScript::new();
                let _injectedScript = rt::guard(&raw mut injectedScript);
                let mut inspectedContext = shared_ptr_InspectedContext::new();
                let _inspectedContext = rt::guard(&raw mut inspectedContext);
                if contextId != 0 {
                    {
                        rt::temp!(t_3, DispatchResponse);
                        V8InspectorSessionImpl::findInjectedScript(
                            t_3.p(),
                            (*this).m_session,
                            contextId,
                            &raw mut injectedScript,
                            &raw mut inspectedContext,
                        );
                        t_3.live()
                    };
                }
                let mut callFrameId = rt::room!(String16);
                RemoteCallFrameId::serialize(
                    &raw mut callFrameId,
                    V8InspectorSessionImpl::isolateId((*this).m_session),
                    contextId,
                    frameOrdinal,
                );
                let _callFrameId = rt::guard(&raw mut callFrameId);
                let this_4 = iterator.op_arrow() as *const StackTraceIterator;
                let loc: Location =
                    DebugStackTraceIterator::GetSourceLocation(this_4 as *const DebugStackTraceIterator);
                let mut scopes = unique_ptr_vector_unique_ptr_Scope::new_5867();
                let _scopes = rt::guard(&raw mut scopes);
                let this_5 = iterator.op_arrow() as *const StackTraceIterator;
                let mut scopeIterator: unique_ptr_ScopeIterator =
                    DebugStackTraceIterator::GetScopeIterator(this_5 as *const DebugStackTraceIterator);
                let _scopeIterator = rt::guard(&raw mut scopeIterator);
                buildScopes(ret, (*this).m_isolate, scopeIterator.get(), injectedScript.get(), &raw mut scopes);
                let _res = rt::guard(ret);
                if !DispatchResponse::IsSuccess(ret) {
                    _res.forget();
                    return;
                }
                let mut protocolReceiver = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0();
                let _protocolReceiver = rt::guard(&raw mut protocolReceiver);
                if injectedScript.to_bool() {
                    let mut receiver = Local_Value::new();
                    let this_6 = iterator.op_arrow() as *const StackTraceIterator;
                    if MaybeLocal_Value::ToLocal_Value(
                        &DebugStackTraceIterator::GetReceiver(this_6 as *const DebugStackTraceIterator),
                        &raw mut receiver,
                    ) {
                        {
                            rt::temp!(t_8, String16);
                            rt::temp!(t_10, WrapOptions);
                            rt::temp!(t_9, WrapOptions);
                            rt::temp!(t_7, DispatchResponse);
                            InjectedScript::wrapObject(
                                t_7.p(),
                                injectedScript.op_arrow(),
                                receiver,
                                {
                                    String16::ctor_i8_ptr(t_8.p(), kBacktraceObjectGroup.p() as *const i8);
                                    t_8.live()
                                },
                                {
                                    WrapOptions::ctor(t_9.p(), {
                                        *t_10.p() = WrapOptions {
                                            mode: wrap_mode::kIdOnly,
                                            serializationOptions: WrapSerializationOptions {
                                                maxDepth: kMaxInt,
                                                additionalParameters: Global_Object::new(),
                                            },
                                        };
                                        t_10.live()
                                    });
                                    t_9.live()
                                },
                                &raw mut protocolReceiver,
                            );
                            DispatchResponse::op_assign(ret, t_7.live())
                        };
                        if !DispatchResponse::IsSuccess(ret) {
                            _res.forget();
                            return;
                        }
                    }
                }
                if !protocolReceiver.to_bool() {
                    {
                        rt::temp!(t_12, RemoteObject_RemoteObjectBuilder_0);
                        rt::temp!(t_11, String16);
                        rt::temp!(t_13, __Cr_unique_ptr_RemoteObject_46b3c);
                        *t_12.p() = RemoteObject::create();
                        *t_13.p() = RemoteObject_RemoteObjectBuilder_2::build(
                            RemoteObject_RemoteObjectBuilder_0::setType(t_12.live(), {
                                String16::ctor_i8_ptr(t_11.p(), *RemoteObject_TypeEnum_Undefined.p());
                                t_11.live()
                            }),
                        );
                        __Cr_unique_ptr_RemoteObject_46b3c::op_assign(&raw mut protocolReceiver, t_13.live())
                    };
                }
                let this_14 = iterator.op_arrow() as *const StackTraceIterator;
                let script: v8_Local_Script_dacc5 =
                    DebugStackTraceIterator::GetScript(this_14 as *const DebugStackTraceIterator);
                let mut location: unique_ptr_Location = {
                    rt::temp!(t_16, Location_LocationBuilder_0);
                    rt::temp!(t_15, String16);
                    *t_16.p() = crate::gen_::src::inspector::protocol::Debugger::Location::create();
                    Location_LocationBuilder_6::build(Location_LocationBuilder_6::setColumnNumber(
                        Location_LocationBuilder_2::setLineNumber(
                            Location_LocationBuilder_0::setScriptId(t_16.live(), {
                                String16::fromInteger(
                                    t_15.p(),
                                    Script::Id(v8_Local_Script_dacc5::op_arrow(&raw const script)),
                                );
                                t_15.live()
                            }),
                            Location::GetLineNumber(&raw const loc),
                        ),
                        Location::GetColumnNumber(&raw const loc),
                    ))
                };
                let _location = rt::guard(&raw mut location);
                let mut frame: __Cr_unique_ptr_CallFrame_bd9ae = {
                    rt::temp!(t_21, CallFrame_CallFrameBuilder_0);
                    rt::temp!(t_17, String16);
                    rt::temp!(t_19, String16);
                    *t_21.p() = CallFrame::create();
                    CallFrame_CallFrameBuilder_126::build(CallFrame_CallFrameBuilder_126::setCanBeRestarted(
                        CallFrame_CallFrameBuilder_62::setThis(
                            CallFrame_CallFrameBuilder_30::setScopeChain(
                                CallFrame_CallFrameBuilder_14::setUrl(
                                    CallFrame_CallFrameBuilder_6::setLocation(
                                        CallFrame_CallFrameBuilder_2::setFunctionName(
                                            CallFrame_CallFrameBuilder_0::setCallFrameId(
                                                t_21.live(),
                                                &raw const callFrameId,
                                            ),
                                            {
                                                toProtocolString(t_17.p(), (*this).m_isolate, {
                                                    let this_18 = iterator.op_arrow() as *const StackTraceIterator;
                                                    DebugStackTraceIterator::GetFunctionDebugName(
                                                        this_18 as *const DebugStackTraceIterator,
                                                    )
                                                });
                                                t_17.live()
                                            },
                                        ),
                                        unique_ptr_Location::new(&raw mut location),
                                    ),
                                    {
                                        String16::ctor(t_19.p());
                                        t_19.live()
                                    },
                                ),
                                unique_ptr_vector_unique_ptr_Scope::new(&raw mut scopes),
                            ),
                            __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut protocolReceiver),
                        ),
                        {
                            let this_20 = iterator.op_arrow() as *const StackTraceIterator;
                            DebugStackTraceIterator::CanBeRestarted(this_20 as *const DebugStackTraceIterator)
                        },
                    ))
                };
                let _frame = rt::guard(&raw mut frame);
                let this_22 = iterator.op_arrow() as *const StackTraceIterator;
                let func_loc: Location =
                    DebugStackTraceIterator::GetFunctionLocation(this_22 as *const DebugStackTraceIterator);
                if !Location::IsEmpty(&raw const func_loc) {
                    {
                        rt::temp!(t_24, Location_LocationBuilder_0);
                        rt::temp!(t_23, String16);
                        CallFrame::setFunctionLocation(
                            frame.op_arrow(),
                            Location_LocationBuilder_6::build(Location_LocationBuilder_6::setColumnNumber(
                                Location_LocationBuilder_2::setLineNumber(
                                    Location_LocationBuilder_0::setScriptId(
                                        {
                                            *t_24.p() =
                                                crate::gen_::src::inspector::protocol::Debugger::Location::create();
                                            t_24.live()
                                        },
                                        {
                                            String16::fromInteger(
                                                t_23.p(),
                                                Script::Id(v8_Local_Script_dacc5::op_arrow(&raw const script)),
                                            );
                                            t_23.live()
                                        },
                                    ),
                                    Location::GetLineNumber(&raw const func_loc),
                                ),
                                Location::GetColumnNumber(&raw const func_loc),
                            )),
                        );
                    }
                }
                let this_25 = iterator.op_arrow() as *const StackTraceIterator;
                let returnValue: Local_Value =
                    DebugStackTraceIterator::GetReturnValue(this_25 as *const DebugStackTraceIterator);
                if !returnValue.base.base.IsEmpty() && injectedScript.to_bool() {
                    let mut value = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0();
                    let _value = rt::guard(&raw mut value);
                    {
                        rt::temp!(t_27, String16);
                        rt::temp!(t_29, WrapOptions);
                        rt::temp!(t_28, WrapOptions);
                        rt::temp!(t_26, DispatchResponse);
                        InjectedScript::wrapObject(
                            t_26.p(),
                            injectedScript.op_arrow(),
                            returnValue,
                            {
                                String16::ctor_i8_ptr(t_27.p(), kBacktraceObjectGroup.p() as *const i8);
                                t_27.live()
                            },
                            {
                                WrapOptions::ctor(t_28.p(), {
                                    *t_29.p() = WrapOptions {
                                        mode: wrap_mode::kIdOnly,
                                        serializationOptions: WrapSerializationOptions {
                                            maxDepth: kMaxInt,
                                            additionalParameters: Global_Object::new(),
                                        },
                                    };
                                    t_29.live()
                                });
                                t_28.live()
                            },
                            &raw mut value,
                        );
                        DispatchResponse::op_assign(ret, t_26.live())
                    };
                    if !DispatchResponse::IsSuccess(ret) {
                        _res.forget();
                        return;
                    }
                    CallFrame::setReturnValue(
                        frame.op_arrow(),
                        __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut value),
                    );
                }
                __Cr_vector_unique_ptr_CallFrame_38dbf::emplace_back_unique_ptr_CallFrame(
                    (*result).op_arrow(),
                    &raw mut frame,
                );
            }
            let this_30 = iterator.op_arrow();
            DebugStackTraceIterator::Advance(this_30 as *mut DebugStackTraceIterator);
            frameOrdinal = frameOrdinal.wrapping_add(1);
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn currentAsyncStackTrace(this: *mut Self) -> __Cr_unique_ptr_StackTrace_d8333 {
        let mut asyncParent = V8Debugger::currentAsyncParent((*this).m_debugger);
        let _asyncParent = rt::guard(&raw mut asyncParent);
        if !asyncParent.to_bool() {
            return __Cr_unique_ptr_StackTrace_d8333::new_default_delete_StackTrace_0_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >());
        }
        AsyncStackTrace::buildInspectorObject(
            asyncParent.op_arrow(),
            (*this).m_debugger,
            V8Debugger::maxAsyncCallChainDepth((*this).m_debugger).wrapping_sub(1),
        )
    }

    pub unsafe fn currentExternalStackTrace(this: *mut Self) -> __Cr_unique_ptr_StackTraceId_8b5b0 {
        let externalParent = V8Debugger::currentExternalParent((*this).m_debugger);
        if V8StackTraceId::IsInvalid(&raw const externalParent) {
            return __Cr_unique_ptr_StackTraceId_8b5b0::new_default_delete_StackTraceId_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        {
            let mut t_3 = rt::room!(V8DebuggerId);
            rt::temp!(t_4, StackTraceId_StackTraceIdBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            *t_4.p() = StackTraceId::create();
            StackTraceId_StackTraceIdBuilder_2::build(StackTraceId_StackTraceIdBuilder_2::setDebuggerId(
                StackTraceId_StackTraceIdBuilder_0::setId(t_4.live(), {
                    stackTraceIdToString(t_1.p(), externalParent.id);
                    t_1.live()
                }),
                {
                    V8DebuggerId::toString(t_2.p(), {
                        V8DebuggerId::ctor_pair_isize_isize(&raw mut t_3, externalParent.debugger_id);
                        &raw mut t_3
                    });
                    t_2.live()
                },
            ))
        }
    }

    pub unsafe fn isPaused(this: *const Self) -> bool {
        V8Debugger::isPausedInContextGroup(
            (*this).m_debugger,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
        )
    }
}

pub unsafe fn getScriptLanguage(ret: *mut String16, script: *const V8DebuggerScript) {
    match V8DebuggerScript::getLanguage(script) {
        v8_debugger_script_language::WebAssembly => {
            String16::ctor_i8_ptr(ret, WebAssembly.p() as *const i8);
            return;
        }
        v8_debugger_script_language::JavaScript => {
            String16::ctor_i8_ptr(ret, JavaScript.p() as *const i8);
            return;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn getDebugSymbolTypeName(type_: WasmScript_DebugSymbols_Type) -> *const i8 {
    match type_ {
        wasm_script_debug_symbols_type::SourceMap => return *DebugSymbols_TypeEnum_SourceMap.p(),
        wasm_script_debug_symbols_type::EmbeddedDWARF => return *DebugSymbols_TypeEnum_EmbeddedDWARF.p(),
        wasm_script_debug_symbols_type::ExternalDWARF => return *DebugSymbols_TypeEnum_ExternalDWARF.p(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn getDebugSymbols(
    script: *const V8DebuggerScript,
    debug_symbols: *mut unique_ptr_vector_unique_ptr_DebugSymbols,
) {
    let mut v8_script_debug_symbols = rt::room!(vector_DebugSymbols);
    V8DebuggerScript::getDebugSymbols(&raw mut v8_script_debug_symbols, script);
    let _v8_script_debug_symbols = rt::guard(&raw mut v8_script_debug_symbols);
    unique_ptr_vector_unique_ptr_DebugSymbols::op_assign(
        debug_symbols,
        &mut rt::scoped(make_unique_vector_unique_ptr_DebugSymbols_0()).0,
    );
    let mut i: usize = 0;
    while i < vector_DebugSymbols::size(&raw const v8_script_debug_symbols) {
        {
            let symbol: *mut WasmScript_DebugSymbols =
                vector_DebugSymbols::op_index(&raw mut v8_script_debug_symbols, i);
            let mut protocolDebugSymbol: unique_ptr_DebugSymbols = {
                rt::temp!(t_2, DebugSymbols_DebugSymbolsBuilder_0);
                rt::temp!(t_1, String16);
                *t_2.p() = DebugSymbols::create();
                DebugSymbols_DebugSymbolsBuilder_2::build(DebugSymbols_DebugSymbolsBuilder_0::setType(t_2.live(), {
                    String16::ctor_i8_ptr(t_1.p(), getDebugSymbolTypeName((*symbol).type_));
                    t_1.live()
                }))
            };
            let _protocolDebugSymbol = rt::guard(&raw mut protocolDebugSymbol);
            if (*symbol).external_url.size() > 0 {
                {
                    rt::temp!(t_3, String16);
                    DebugSymbols::setExternalURL(protocolDebugSymbol.op_arrow(), {
                        String16::ctor_i8_ptr_usize(
                            t_3.p(),
                            (*symbol).external_url.data(),
                            (*symbol).external_url.size(),
                        );
                        t_3.live()
                    });
                }
            }
            vector_unique_ptr_DebugSymbols::emplace_back_unique_ptr_DebugSymbols(
                (*debug_symbols).op_arrow(),
                &raw mut protocolDebugSymbol,
            );
        }
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredMakeWeakScope {
    pub script_: *mut V8DebuggerScript,
}

impl rt::Destroy for DeferredMakeWeakScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeferredMakeWeakScope) { DeferredMakeWeakScope::dtor(this) }
}

impl DeferredMakeWeakScope {
    #[inline]
    pub unsafe fn new(script: *mut V8DebuggerScript) -> Self { Self { script_: script } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { V8DebuggerScript::MakeWeak((*this).script_); }
}

impl V8DebuggerAgentImpl {
    pub unsafe fn didParseSource(this: *mut Self, mut script: unique_ptr_V8DebuggerScript) {
        let _script = rt::guard(&raw mut script);
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        if V8DebuggerScript::hadCompileError(script.op_arrow()) {
            let mut scriptSource = rt::room!(String16);
            V8DebuggerScript::source(&raw mut scriptSource, script.op_arrow(), 0, (2147483647u32 * 2 + 1) as usize);
            let _scriptSource = rt::guard(&raw mut scriptSource);
            {
                rt::temp!(t_1, String16);
                V8DebuggerScript::setSourceURL(script.op_arrow(), {
                    findSourceURL(t_1.p(), &raw const scriptSource, false);
                    t_1.live()
                });
            }
            {
                rt::temp!(t_2, String16);
                V8DebuggerScript::setSourceMappingURL(script.op_arrow(), {
                    findSourceMapURL(t_2.p(), &raw const scriptSource, false);
                    t_2.live()
                });
            }
            {
                rt::temp!(t_3, String16);
                V8DebuggerScript::setBuildId(script.op_arrow(), {
                    findDebugId(t_3.p(), &raw const scriptSource, false);
                    t_3.live()
                });
            }
        }
        let contextId = V8DebuggerScript::executionContextId(script.op_arrow());
        let contextGroupId = V8InspectorImpl::contextGroupId((*this).m_inspector, contextId);
        let mut inspected = V8InspectorImpl::getContext_i32((*this).m_inspector, contextGroupId, contextId);
        let _inspected = rt::guard(&raw mut inspected);
        let mut executionContextAuxData = unique_ptr_DictionaryValue::new_default_delete_DictionaryValue_0();
        let _executionContextAuxData = rt::guard(&raw mut executionContextAuxData);
        if inspected.to_bool() {
            // Script reused between different groups/sessions can have a stale
            // execution context id.
            let mut aux = rt::room!(String16);
            InspectedContext::auxData(&raw mut aux, inspected.op_arrow());
            let _aux = rt::guard(&raw mut aux);
            let mut cbor = vector_u8::new();
            let _cbor = rt::guard(&raw mut cbor);
            ConvertJSONToCBOR_span_const_u16(
                span_const_u16::new_const_u16_ptr(
                    String16::characters16(&raw const aux),
                    String16::length(&raw const aux),
                ),
                &raw mut cbor,
            );
            unique_ptr_DictionaryValue::op_assign(
                &raw mut executionContextAuxData,
                &mut rt::scoped(DictionaryValue::cast_unique_ptr_Value(
                    crate::gen_::src::inspector::protocol::Protocol::Value::parseBinary(
                        vector_u8::data(&raw mut cbor),
                        vector_u8::size(&raw const cbor),
                    ),
                ))
                .0,
            );
        }
        let mut hasSourceURLComment = V8DebuggerScript::hasSourceURLComment(script.op_arrow());
        let mut isModule = V8DebuggerScript::isModule(script.op_arrow());
        let mut scriptId = rt::room!(String16);
        String16::v8_inspector_ctor_String16_ref_58ce5(
            &raw mut scriptId,
            V8DebuggerScript::scriptId(script.op_arrow()),
        );
        let _scriptId = rt::guard(&raw mut scriptId);
        let mut scriptURL = rt::room!(String16);
        String16::v8_inspector_ctor_String16_ref_58ce5(
            &raw mut scriptURL,
            V8DebuggerScript::sourceURL(script.op_arrow()),
        );
        let _scriptURL = rt::guard(&raw mut scriptURL);
        let mut embedderName = rt::room!(String16);
        String16::v8_inspector_ctor_String16_ref_58ce5(
            &raw mut embedderName,
            V8DebuggerScript::embedderName(script.op_arrow()),
        );
        let _embedderName = rt::guard(&raw mut embedderName);
        let mut scriptLanguage = rt::room!(String16);
        getScriptLanguage(&raw mut scriptLanguage, script.op_deref_V8DebuggerScript_ptr_0());
        let _scriptLanguage = rt::guard(&raw mut scriptLanguage);
        let mut codeOffset = optional_i32::__Cr_new_c1160();
        let mut debugSymbols = unique_ptr_vector_unique_ptr_DebugSymbols::new_d5fb();
        let _debugSymbols = rt::guard(&raw mut debugSymbols);
        if V8DebuggerScript::getLanguage(script.op_arrow()) == v8_debugger_script_language::WebAssembly {
            codeOffset =
                optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(V8DebuggerScript::codeOffset(script.op_arrow()));
            getDebugSymbols(script.op_deref_V8DebuggerScript_ptr_0(), &raw mut debugSymbols);
        }
        shared_ptr_V8DebuggerScript::op_assign_V8DebuggerScript_c62d(
            unordered_map_String16_4913::op_index(&raw mut (*this).m_scripts, &raw const scriptId),
            &raw mut script,
        );
        let scriptIterator = unordered_map_String16_4913::find(&raw mut (*this).m_scripts, &raw const scriptId);
        let scriptRef: *mut V8DebuggerScript = (*scriptIterator.op_arrow()).second.get();
        // Release the strong reference once we exit 'didParseSource', to get notified
        // when debugger is the only one that holds the script. Has to be done after
        // script was added to m_scripts.
        let _weak_scope = rt::scoped(DeferredMakeWeakScope::new(scriptRef));
        // V8 could create functions for parsed scripts before reporting and asks
        // inspector about blackboxed state, we should reset state each time when we
        // make any change that change isFunctionBlackboxed output - adding parsed
        // script is changing.
        V8DebuggerScript::resetBlackboxedStateCache(scriptRef);
        let mut sourceMapURLParam = rt::room!(optional_String16);
        optional_String16::__Cr_ctor_String16_ref_0_String16_ref_389_4c403(
            &raw mut sourceMapURLParam,
            V8DebuggerScript::sourceMappingURL(scriptRef),
        );
        let _sourceMapURLParam = rt::guard(&raw mut sourceMapURLParam);
        let hasSourceURLParam =
            if hasSourceURLComment { &raw mut hasSourceURLComment } else { std::ptr::null_mut::<bool>() }
                as *const bool;
        let isModuleParam = if isModule { &raw mut isModule } else { std::ptr::null_mut::<bool>() } as *const bool;
        let mut stack = V8StackTraceImpl::capture(V8InspectorImpl::debugger((*this).m_inspector), 1);
        let _stack = rt::guard(&raw mut stack);
        let mut stackTrace: __Cr_unique_ptr_StackTrace_d8333 = if stack.to_bool()
            && !{
                let this_5 = stack.op_arrow() as *const V8StackTraceImpl;
                V8StackTraceImpl::isEmpty(this_5)
            } {
            V8StackTraceImpl::buildInspectorObjectImpl_i32(stack.op_arrow(), (*this).m_debugger, 0)
        } else {
            __Cr_unique_ptr_StackTrace_d8333::new_default_delete_StackTrace_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            )
        };
        let _stackTrace = rt::guard(&raw mut stackTrace);
        if V8DebuggerScript::hadCompileError(scriptRef) {
            {
                rt::temp!(t_6, String16);
                rt::temp!(t_7, optional_String16);
                rt::temp!(t_8, optional_String16);
                rt::temp!(t_9, optional_String16);
                Frontend::scriptFailedToParse(
                    &raw mut (*this).m_frontend,
                    &raw const scriptId,
                    &raw const scriptURL,
                    V8DebuggerScript::startLine(scriptRef),
                    V8DebuggerScript::startColumn(scriptRef),
                    V8DebuggerScript::endLine(scriptRef),
                    V8DebuggerScript::endColumn(scriptRef),
                    contextId,
                    V8DebuggerScript::hash(scriptRef),
                    {
                        V8DebuggerScript::buildId(t_6.p(), scriptRef);
                        t_6.live()
                    },
                    unique_ptr_DictionaryValue::new(&raw mut executionContextAuxData),
                    {
                        optional_String16::ctor(t_7.p(), &raw mut sourceMapURLParam);
                        t_7.live()
                    },
                    optional_bool::new_bool_ptr_ref_0(hasSourceURLParam),
                    optional_bool::new_bool_ptr_ref_0(isModuleParam),
                    optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(V8DebuggerScript::length(scriptRef)),
                    __Cr_unique_ptr_StackTrace_d8333::new(&raw mut stackTrace),
                    codeOffset,
                    {
                        optional_String16::ctor_String16_0(t_8.p(), &raw mut scriptLanguage);
                        t_8.live()
                    },
                    {
                        optional_String16::__Cr_ctor_String16_ref_0_String16_ref_389_92b0b(
                            t_9.p(),
                            &raw mut embedderName,
                        );
                        t_9.live()
                    },
                );
            }
            return;
        }
        let breakpointHints: *mut DictionaryValue = {
            rt::temp!(t_10, String16);
            DictionaryValue::getObject((*this).m_state, {
                String16::ctor_i8_ptr(t_10.p(), breakpointHints_.p() as *const i8);
                t_10.live()
            })
        };
        let mut resolvedBreakpoints = rt::room!(map_String16_unique_ptr_Location);
        map_String16_unique_ptr_Location::ctor(&raw mut resolvedBreakpoints);
        let _resolvedBreakpoints = rt::guard(&raw mut resolvedBreakpoints);
        let mut begin_1 = map_String16_BreakpointInfo::begin(&raw mut (*this).m_urlBreakpoints);
        let end_1 = map_String16_BreakpointInfo::end(&raw mut (*this).m_urlBreakpoints);
        while op_ne___map_iterator_1bb1_ref(begin_1, end_1) {
            'next: {
                let pair: *const pair_const_String16_BreakpointInfo = __map_iterator_1bb1::op_deref(&raw const begin_1);
                let breakpointId: *const String16 = &raw const (*pair).first;
                let info: *const V8DebuggerAgentImpl_BreakpointInfo = &raw const (*pair).second;
                let mut matcher = rt::room!(Matcher);
                Matcher::ctor(
                    &raw mut matcher,
                    (*this).m_inspector,
                    (*info).breakpoint_type,
                    &raw const (*info).selector,
                );
                let _matcher = rt::guard(&raw mut matcher);
                if !Matcher::matches(&raw mut matcher, scriptRef) {
                    break 'next;
                }
                let mut lineNumber = (*info).line_number;
                let mut columnNumber = optional_i32::value_or_i32_const(&raw const (*info).column_number, &mut 0);
                let hint: *mut DictionaryValue = if !breakpointHints.is_null() {
                    DictionaryValue::getObject(breakpointHints, breakpointId)
                } else {
                    std::ptr::null_mut::<DictionaryValue>()
                };
                if !hint.is_null() {
                    adjustBreakpointLocation(scriptRef, hint, &raw mut lineNumber, &raw mut columnNumber);
                }
                let mut location = Self::setBreakpointImpl_String16_ref(
                    this,
                    breakpointId,
                    &raw const scriptId,
                    &raw const (*info).condition,
                    lineNumber,
                    columnNumber,
                );
                let _location = rt::guard(&raw mut location);
                if location.to_bool() {
                    map_String16_unique_ptr_Location::emplace_String16_ref_unique_ptr_Location(
                        &raw mut resolvedBreakpoints,
                        breakpointId,
                        &raw mut location,
                    );
                }
            }
            __map_iterator_1bb1::op_inc(&raw mut begin_1);
        }
        let mut resolvedBreakpointObjects: unique_ptr_4769 =
            if !map_String16_unique_ptr_Location::empty(&raw const resolvedBreakpoints) {
                make_unique_ee7c()
            } else {
                unique_ptr_4769::new_21e7(std::ptr::null_mut::<rt::c_void>())
            };
        let _resolvedBreakpointObjects = rt::guard(&raw mut resolvedBreakpointObjects);
        let mut begin_2 = map_String16_unique_ptr_Location::begin(&raw mut resolvedBreakpoints);
        let end_2 = map_String16_unique_ptr_Location::end(&raw mut resolvedBreakpoints);
        while op_ne___map_iterator_f1ee_ref(begin_2, end_2) {
            let pair: *const pair_const_String16_e0de = __map_iterator_f1ee::op_deref(&raw const begin_2);
            vector_unique_ptr_ResolvedBreakpoint::emplace_back_unique_ptr_ResolvedBreakpoint(
                resolvedBreakpointObjects.op_arrow(),
                &mut rt::scoped(ResolvedBreakpoint_ResolvedBreakpointBuilder_6::build(
                    ResolvedBreakpoint_ResolvedBreakpointBuilder_2::setLocation(
                        ResolvedBreakpoint_ResolvedBreakpointBuilder_0::setBreakpointId(
                            &mut rt::scoped(ResolvedBreakpoint::create()).0,
                            &raw const (*pair).first,
                        ),
                        ProtocolObject_Location::Clone_((*pair).second.op_arrow() as *const ProtocolObject_Location),
                    ),
                ))
                .0,
            );
            __map_iterator_f1ee::op_inc(&raw mut begin_2);
        }
        {
            rt::temp!(t_11, String16);
            rt::temp!(t_12, optional_String16);
            rt::temp!(t_13, optional_String16);
            rt::temp!(t_14, optional_String16);
            Frontend::scriptParsed(
                &raw mut (*this).m_frontend,
                &raw const scriptId,
                &raw const scriptURL,
                V8DebuggerScript::startLine(scriptRef),
                V8DebuggerScript::startColumn(scriptRef),
                V8DebuggerScript::endLine(scriptRef),
                V8DebuggerScript::endColumn(scriptRef),
                contextId,
                V8DebuggerScript::hash(scriptRef),
                {
                    V8DebuggerScript::buildId(t_11.p(), scriptRef);
                    t_11.live()
                },
                unique_ptr_DictionaryValue::new(&raw mut executionContextAuxData),
                optional_bool::new_bool_0(false),
                {
                    optional_String16::ctor(t_12.p(), &raw mut sourceMapURLParam);
                    t_12.live()
                },
                optional_bool::new_bool_ptr_ref_0(hasSourceURLParam),
                optional_bool::new_bool_ptr_ref_0(isModuleParam),
                optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(V8DebuggerScript::length(scriptRef)),
                __Cr_unique_ptr_StackTrace_d8333::new(&raw mut stackTrace),
                codeOffset,
                {
                    optional_String16::ctor_String16_0(t_13.p(), &raw mut scriptLanguage);
                    t_13.live()
                },
                unique_ptr_vector_unique_ptr_DebugSymbols::new(&raw mut debugSymbols),
                {
                    optional_String16::__Cr_ctor_String16_ref_0_String16_ref_389_92b0b(t_14.p(), &raw mut embedderName);
                    t_14.live()
                },
                unique_ptr_4769::new(&raw mut resolvedBreakpointObjects),
            );
        }
        let mut begin_3 = map_String16_unique_ptr_Location::begin(&raw mut resolvedBreakpoints);
        let end_3 = map_String16_unique_ptr_Location::end(&raw mut resolvedBreakpoints);
        while op_ne___map_iterator_f1ee_ref(begin_3, end_3) {
            let pair: *mut pair_const_String16_e0de = __map_iterator_f1ee::op_deref(&raw const begin_3);
            Frontend::breakpointResolved(
                &raw mut (*this).m_frontend,
                &raw const (*pair).first,
                unique_ptr_Location::new(&raw mut (*pair).second),
            );
            __map_iterator_f1ee::op_inc(&raw mut begin_3);
        }
        Self::setScriptInstrumentationBreakpointIfNeeded(this, scriptRef);
    }

    pub unsafe fn setScriptInstrumentationBreakpointIfNeeded(this: *mut Self, scriptRef: *mut V8DebuggerScript) {
        let breakpoints: *mut DictionaryValue = {
            rt::temp!(t_1, String16);
            DictionaryValue::getObject((*this).m_state, {
                String16::ctor_i8_ptr(t_1.p(), instrumentationBreakpoints.p() as *const i8);
                t_1.live()
            })
        };
        if breakpoints.is_null() {
            return;
        }
        let isBlackboxed: bool = {
            let mut t_2 = rt::room!(Location);
            let mut t_3 = rt::room!(Location);
            Self::isFunctionBlackboxed(
                this,
                V8DebuggerScript::scriptId(scriptRef),
                {
                    Location::ctor_i32(&raw mut t_2, 0, 0);
                    &raw mut t_2
                },
                {
                    Location::ctor_i32(
                        &raw mut t_3,
                        V8DebuggerScript::endLine(scriptRef),
                        V8DebuggerScript::endColumn(scriptRef),
                    );
                    &raw mut t_3
                },
            )
        };
        if isBlackboxed {
            return;
        }
        let mut sourceMapURL = rt::room!(String16);
        String16::v8_inspector_ctor_String16_ref_58ce5(
            &raw mut sourceMapURL,
            V8DebuggerScript::sourceMappingURL(scriptRef),
        );
        let _sourceMapURL = rt::guard(&raw mut sourceMapURL);
        let mut breakpointId = rt::room!(String16);
        {
            rt::temp!(t_4, String16);
            String16::ctor_i8_ptr(t_4.p(), *BeforeScriptExecution.p());
            generateInstrumentationBreakpointId(&raw mut breakpointId, t_4.live());
        }
        let _breakpointId = rt::guard(&raw mut breakpointId);
        if DictionaryValue::get(breakpoints, &raw const breakpointId).is_null() {
            if String16::isEmpty(&raw const sourceMapURL) {
                return;
            }
            {
                rt::temp!(t_6, String16);
                rt::temp!(t_5, String16);
                generateInstrumentationBreakpointId(t_5.p(), {
                    String16::ctor_i8_ptr(t_6.p(), *BeforeScriptWithSourceMapExecution.p());
                    t_6.live()
                });
                String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut breakpointId, t_5.live())
            };
            if DictionaryValue::get(breakpoints, &raw const breakpointId).is_null() {
                return;
            }
        }
        let mut debuggerBreakpointId: i32 = 0;
        if !V8DebuggerScript::setInstrumentationBreakpoint(scriptRef, &raw mut debuggerBreakpointId) {
            return;
        }
        String16::v8_inspector_op_assign_String16_ref_1bcf5(
            unordered_map_i32_String16::__Cr_op_index_i32_ref_5b452(
                &raw mut (*this).m_debuggerBreakpointIdToBreakpointId,
                &raw const debuggerBreakpointId,
            ),
            &raw const breakpointId,
        );
        vector_i32::__Cr_push_back_i32_ref_d2721(
            unordered_map_String16_vector_i32::op_index(
                &raw mut (*this).m_breakpointIdToDebuggerBreakpointIds,
                &raw const breakpointId,
            ),
            &raw const debuggerBreakpointId,
        );
    }

    pub unsafe fn didPauseOnInstrumentation(this: *mut Self, instrumentationId: i32) {
        let mut breakReason = rt::room!(String16);
        String16::ctor_i8_ptr(&raw mut breakReason, *ReasonEnum_Other_deda9.p());
        let _breakReason = rt::guard(&raw mut breakReason);
        let mut breakAuxData = unique_ptr_DictionaryValue::new_default_delete_DictionaryValue_0();
        let _breakAuxData = rt::guard(&raw mut breakAuxData);
        let mut protocolCallFrames = __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100::new_1018();
        let _protocolCallFrames = rt::guard(&raw mut protocolCallFrames);
        let mut response = rt::room!(DispatchResponse);
        Self::currentCallFrames(&raw mut response, this, &raw mut protocolCallFrames);
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100::op_assign(
                &raw mut protocolCallFrames,
                &mut rt::scoped(__Cr_make_unique_vector_unique_ptr_CallFrame_0_712_e3757()).0,
            );
        }
        if !op_eq___hash_map_iterator_a046_ref(
            unordered_map_i32_String16::find(
                &raw mut (*this).m_debuggerBreakpointIdToBreakpointId,
                &raw const instrumentationId,
            ),
            unordered_map_i32_String16::end(&raw mut (*this).m_debuggerBreakpointIdToBreakpointId),
        ) {
            if !__Cr_vector_unique_ptr_CallFrame_38dbf::empty(protocolCallFrames.op_arrow()) {
                (*this).m_instrumentationFinished = false;
                {
                    rt::temp!(t_1, String16);
                    String16::ctor_i8_ptr(t_1.p(), *ReasonEnum_Instrumentation_766cc.p());
                    String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut breakReason, t_1.live())
                };
                let mut scriptId = rt::room!(String16);
                crate::gen_::src::inspector::protocol::Debugger::Location::getScriptId(
                    &raw mut scriptId,
                    CallFrame::getLocation(
                        (*__Cr_vector_unique_ptr_CallFrame_38dbf::at(protocolCallFrames.op_arrow(), 0)).op_arrow(),
                    ),
                );
                let _scriptId = rt::guard(&raw mut scriptId);
                let script: *const shared_ptr_V8DebuggerScript =
                    unordered_map_String16_4913::op_index(&raw mut (*this).m_scripts, &raw const scriptId);
                unique_ptr_DictionaryValue::op_assign(
                    &raw mut breakAuxData,
                    &mut rt::scoped(DictionaryValue::create()).0,
                );
                {
                    rt::temp!(t_2, String16);
                    DictionaryValue::setString(
                        breakAuxData.op_arrow(),
                        {
                            String16::ctor_i8_ptr(t_2.p(), c"scriptId".as_ptr());
                            t_2.live()
                        },
                        V8DebuggerScript::scriptId((*script).op_arrow()),
                    );
                }
                {
                    rt::temp!(t_3, String16);
                    DictionaryValue::setString(
                        breakAuxData.op_arrow(),
                        {
                            String16::ctor_i8_ptr(t_3.p(), c"url".as_ptr());
                            t_3.live()
                        },
                        V8DebuggerScript::sourceURL((*script).op_arrow()),
                    );
                }
                if !String16::isEmpty(V8DebuggerScript::sourceMappingURL((*script).op_arrow())) {
                    {
                        rt::temp!(t_4, String16);
                        DictionaryValue::setString(
                            breakAuxData.op_arrow(),
                            {
                                String16::ctor_i8_ptr(t_4.p(), c"sourceMapURL".as_ptr());
                                t_4.live()
                            },
                            V8DebuggerScript::sourceMappingURL((*script).op_arrow()),
                        );
                    }
                }
            }
        }
        Frontend::paused(
            &raw mut (*this).m_frontend,
            __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100::new(&raw mut protocolCallFrames),
            &raw const breakReason,
            unique_ptr_DictionaryValue::new(&raw mut breakAuxData),
            make_unique_vector_String16_0(),
            Self::currentAsyncStackTrace(this),
            Self::currentExternalStackTrace(this),
            __Cr_unique_ptr_StackTraceId_8b5b0::new_default_delete_StackTraceId_0(),
        );
    }

    pub unsafe fn didPause(
        this: *mut Self,
        contextId: i32,
        exception: Local_Value,
        hitBreakpoints: *const vector_i32,
        exceptionType: ExceptionType,
        isUncaught: bool,
        breakReasons: BreakReasons,
    ) {
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        // The step that owned the skip list and enter ranges is over. Every new step
        // command supplies its own.
        unordered_map_String16_vector_pair_i32_i32::clear(&raw mut (*this).m_skipList);
        unordered_map_String16_vector_pair_i32_i32::clear(&raw mut (*this).m_enterRanges);
        let mut hitReasons = vector_b469::new();
        let _hitReasons = rt::guard(&raw mut hitReasons);
        if breakReasons.contains(break_reason::kOOM) {
            {
                let mut t_2: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                let mut t_3 = rt::room!(pair_const_i8_ptr_mutrtcvoid);
                rt::temp!(t_1, pair_String16_5977);
                pair_String16_5977::ctor_const_i8_ptr_mutrtcvoid_0(t_1.p(), {
                    t_3 = make_pair_i8_ptr_ref_mutrtcvoid(*ReasonEnum_OOM_249d2.p(), &raw mut t_2);
                    &raw mut t_3
                });
                vector_b469::push_back(&raw mut hitReasons, t_1.live());
            }
        } else if breakReasons.contains(break_reason::kAssert) {
            {
                let mut t_5: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                let mut t_6 = rt::room!(pair_const_i8_ptr_mutrtcvoid);
                rt::temp!(t_4, pair_String16_5977);
                pair_String16_5977::ctor_const_i8_ptr_mutrtcvoid_0(t_4.p(), {
                    t_6 = make_pair_i8_ptr_ref_mutrtcvoid(*ReasonEnum_Assert_f2262.p(), &raw mut t_5);
                    &raw mut t_6
                });
                vector_b469::push_back(&raw mut hitReasons, t_4.live());
            }
        } else if breakReasons.contains(break_reason::kException) {
            let mut injectedScript = shared_ptr_InjectedScript::new();
            let _injectedScript = rt::guard(&raw mut injectedScript);
            let mut inspectedContext = shared_ptr_InspectedContext::new();
            let _inspectedContext = rt::guard(&raw mut inspectedContext);
            {
                rt::temp!(t_7, DispatchResponse);
                V8InspectorSessionImpl::findInjectedScript(
                    t_7.p(),
                    (*this).m_session,
                    contextId,
                    &raw mut injectedScript,
                    &raw mut inspectedContext,
                );
                t_7.live()
            };
            if injectedScript.to_bool() {
                let mut breakReason = rt::room!(String16);
                String16::ctor_i8_ptr(
                    &raw mut breakReason,
                    if exceptionType as i32 == kPromiseRejection as i32 {
                        *ReasonEnum_PromiseRejection_eb5fc.p()
                    } else {
                        *ReasonEnum_Exception_b69c9.p()
                    },
                );
                let _breakReason = rt::guard(&raw mut breakReason);
                let mut obj = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0();
                let _obj = rt::guard(&raw mut obj);
                {
                    rt::temp!(t_9, String16);
                    rt::temp!(t_11, WrapOptions);
                    rt::temp!(t_10, WrapOptions);
                    rt::temp!(t_8, DispatchResponse);
                    InjectedScript::wrapObject(
                        t_8.p(),
                        injectedScript.op_arrow(),
                        exception,
                        {
                            String16::ctor_i8_ptr(t_9.p(), kBacktraceObjectGroup.p() as *const i8);
                            t_9.live()
                        },
                        {
                            WrapOptions::ctor(t_10.p(), {
                                *t_11.p() = WrapOptions {
                                    mode: wrap_mode::kIdOnly,
                                    serializationOptions: WrapSerializationOptions {
                                        maxDepth: kMaxInt,
                                        additionalParameters: Global_Object::new(),
                                    },
                                };
                                t_11.live()
                            });
                            t_10.live()
                        },
                        &raw mut obj,
                    );
                    t_8.live()
                };
                let mut breakAuxData = unique_ptr_DictionaryValue::new_default_delete_DictionaryValue_0();
                let _breakAuxData = rt::guard(&raw mut breakAuxData);
                if obj.to_bool() {
                    let mut serialized = vector_u8::new();
                    let _serialized = rt::guard(&raw mut serialized);
                    let this_12 = obj.op_arrow() as *const RemoteObject;
                    RemoteObject::AppendSerialized(this_12, &raw mut serialized);
                    unique_ptr_DictionaryValue::op_assign(
                        &raw mut breakAuxData,
                        &mut rt::scoped(DictionaryValue::cast_unique_ptr_Value(
                            crate::gen_::src::inspector::protocol::Protocol::Value::parseBinary(
                                vector_u8::data(&raw mut serialized),
                                vector_u8::size(&raw const serialized),
                            ),
                        ))
                        .0,
                    );
                    {
                        rt::temp!(t_13, String16);
                        DictionaryValue::setBoolean(
                            breakAuxData.op_arrow(),
                            {
                                String16::ctor_i8_ptr(t_13.p(), c"uncaught".as_ptr());
                                t_13.live()
                            },
                            isUncaught,
                        );
                    }
                }
                {
                    rt::temp!(t_14, pair_String16_5977);
                    make_pair_String16_ref_6db0(t_14.p(), &raw mut breakReason, &raw mut breakAuxData);
                    vector_b469::push_back(&raw mut hitReasons, t_14.live());
                }
            }
        }
        if breakReasons.contains(break_reason::kStep) || breakReasons.contains(break_reason::kAsyncStep) {
            {
                let mut t_16: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                let mut t_17 = rt::room!(pair_const_i8_ptr_mutrtcvoid);
                rt::temp!(t_15, pair_String16_5977);
                pair_String16_5977::ctor_const_i8_ptr_mutrtcvoid_0(t_15.p(), {
                    t_17 = make_pair_i8_ptr_ref_mutrtcvoid(*ReasonEnum_Step_011a1.p(), &raw mut t_16);
                    &raw mut t_17
                });
                vector_b469::push_back(&raw mut hitReasons, t_15.live());
            }
        }
        let mut hitBreakpointIds = make_unique_vector_String16_0();
        let _hitBreakpointIds = rt::guard(&raw mut hitBreakpointIds);
        let mut hitRegularBreakpoint: bool = false;
        for id in rt::each(vector_i32::begin_const(hitBreakpoints).__i_, vector_i32::end_const(hitBreakpoints).__i_) {
            let breakpointIterator =
                unordered_map_i32_String16::find(&raw mut (*this).m_debuggerBreakpointIdToBreakpointId, id);
            if op_eq___hash_map_iterator_a046_ref(
                breakpointIterator,
                unordered_map_i32_String16::end(&raw mut (*this).m_debuggerBreakpointIdToBreakpointId),
            ) {
                continue;
            }
            let breakpointId: *const String16 = &raw const (*breakpointIterator.op_arrow()).second;
            vector_String16::emplace_back_String16_ref(hitBreakpointIds.op_arrow(), breakpointId);
            let mut type_: BreakpointType = 0;
            let url_breakpoint = map_String16_BreakpointInfo::find(&raw mut (*this).m_urlBreakpoints, breakpointId);
            if op_ne___map_iterator_1bb1_ref(
                url_breakpoint,
                map_String16_BreakpointInfo::end(&raw mut (*this).m_urlBreakpoints),
            ) {
                type_ = (*__map_iterator_1bb1::op_arrow(&raw const url_breakpoint)).second.breakpoint_type;
            } else {
                parseBreakpointId(
                    breakpointId,
                    &raw mut type_,
                    std::ptr::null_mut::<String16>(),
                    std::ptr::null_mut::<i32>(),
                    std::ptr::null_mut::<i32>(),
                );
            }
            if type_ == breakpoint_type::kDebugCommand {
                {
                    let mut t_19: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                    let mut t_20 = rt::room!(pair_const_i8_ptr_mutrtcvoid);
                    rt::temp!(t_18, pair_String16_5977);
                    pair_String16_5977::ctor_const_i8_ptr_mutrtcvoid_0(t_18.p(), {
                        t_20 = make_pair_i8_ptr_ref_mutrtcvoid(*ReasonEnum_DebugCommand_0ae99.p(), &raw mut t_19);
                        &raw mut t_20
                    });
                    vector_b469::push_back(&raw mut hitReasons, t_18.live());
                }
            } else {
                hitRegularBreakpoint = true;
            }
        }
        let mut i: usize = 0;
        while i < vector_b469::size(&raw const (*this).m_breakReason) {
            vector_b469::push_back(&raw mut hitReasons, vector_b469::op_index(&raw mut (*this).m_breakReason, i));
            i = i.wrapping_add(1);
        }
        Self::clearBreakDetails(this);
        // Make sure that we only include (other: nullptr) once.
        let mut otherHitReason = rt::room!(pair_String16_5977);
        pair_String16_5977::ctor_const_i8_ptr_mutrtcvoid_0(
            &raw mut otherHitReason,
            &mut make_pair_i8_ptr_ref_mutrtcvoid(*ReasonEnum_Other_deda9.p(), &mut std::ptr::null_mut::<rt::c_void>()),
        );
        let _otherHitReason = rt::guard(&raw mut otherHitReason);
        let otherBreakReasons: bool = hitRegularBreakpoint || hitBreakReasonEncodedAsOther(breakReasons);
        if otherBreakReasons
            && op_eq___wrap_iter_2cb0_ref(
                find_3642(
                    vector_b469::begin(&raw mut hitReasons),
                    vector_b469::end(&raw mut hitReasons),
                    &raw const otherHitReason,
                ),
                vector_b469::end(&raw mut hitReasons),
            )
        {
            {
                let mut t_22: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
                let mut t_23 = rt::room!(pair_const_i8_ptr_mutrtcvoid);
                rt::temp!(t_21, pair_String16_5977);
                pair_String16_5977::ctor_const_i8_ptr_mutrtcvoid_0(t_21.p(), {
                    t_23 = make_pair_i8_ptr_ref_mutrtcvoid(*ReasonEnum_Other_deda9.p(), &raw mut t_22);
                    &raw mut t_23
                });
                vector_b469::push_back(&raw mut hitReasons, t_21.live());
            }
        }
        let mut breakReason = rt::room!(String16);
        String16::ctor_i8_ptr(&raw mut breakReason, *ReasonEnum_Other_deda9.p());
        let _breakReason_2 = rt::guard(&raw mut breakReason);
        let mut breakAuxData = unique_ptr_DictionaryValue::new_default_delete_DictionaryValue_0();
        let _breakAuxData_2 = rt::guard(&raw mut breakAuxData);
        if vector_b469::size(&raw const hitReasons) == 1 {
            String16::v8_inspector_op_assign_String16_ref_1bcf5(
                &raw mut breakReason,
                &raw const (*vector_b469::op_index(&raw mut hitReasons, 0)).first,
            );
            unique_ptr_DictionaryValue::op_assign(
                &raw mut breakAuxData,
                &raw mut (*vector_b469::op_index(&raw mut hitReasons, 0)).second,
            );
        } else if vector_b469::size(&raw const hitReasons) > 1 {
            {
                rt::temp!(t_24, String16);
                String16::ctor_i8_ptr(t_24.p(), *ReasonEnum_Ambiguous_6c9b2.p());
                String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut breakReason, t_24.live())
            };
            let mut reasons = ListValue::create();
            let _reasons = rt::guard(&raw mut reasons);
            let mut i: usize = 0;
            while i < vector_b469::size(&raw const hitReasons) {
                {
                    let mut reason = DictionaryValue::create();
                    let _reason = rt::guard(&raw mut reason);
                    {
                        rt::temp!(t_25, String16);
                        DictionaryValue::setString(
                            reason.op_arrow(),
                            {
                                String16::ctor_i8_ptr(t_25.p(), c"reason".as_ptr());
                                t_25.live()
                            },
                            &raw const (*vector_b469::op_index(&raw mut hitReasons, i)).first,
                        );
                    }
                    if (*vector_b469::op_index(&raw mut hitReasons, i)).second.to_bool() {
                        {
                            rt::temp!(t_26, String16);
                            DictionaryValue::setObject(
                                reason.op_arrow(),
                                {
                                    String16::ctor_i8_ptr(t_26.p(), c"auxData".as_ptr());
                                    t_26.live()
                                },
                                unique_ptr_DictionaryValue::new(
                                    &raw mut (*vector_b469::op_index(&raw mut hitReasons, i)).second,
                                ),
                            );
                        }
                    }
                    ListValue::pushValue(
                        reasons.op_arrow(),
                        unique_ptr_Value::new_DictionaryValue_d2cc(&raw mut reason),
                    );
                }
                i = i.wrapping_add(1);
            }
            unique_ptr_DictionaryValue::op_assign(&raw mut breakAuxData, &mut rt::scoped(DictionaryValue::create()).0);
            {
                rt::temp!(t_27, String16);
                DictionaryValue::setArray(
                    breakAuxData.op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_27.p(), c"reasons".as_ptr());
                        t_27.live()
                    },
                    unique_ptr_ListValue::new(&raw mut reasons),
                );
            }
        }
        let mut protocolCallFrames = __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100::new_1018();
        let _protocolCallFrames = rt::guard(&raw mut protocolCallFrames);
        let mut response = rt::room!(DispatchResponse);
        Self::currentCallFrames(&raw mut response, this, &raw mut protocolCallFrames);
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100::op_assign(
                &raw mut protocolCallFrames,
                &mut rt::scoped(__Cr_make_unique_vector_unique_ptr_CallFrame_0_712_e3757()).0,
            );
        }
        Frontend::paused(
            &raw mut (*this).m_frontend,
            __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100::new(&raw mut protocolCallFrames),
            &raw const breakReason,
            unique_ptr_DictionaryValue::new(&raw mut breakAuxData),
            unique_ptr_vector_String16::new(&raw mut hitBreakpointIds),
            Self::currentAsyncStackTrace(this),
            Self::currentExternalStackTrace(this),
            __Cr_unique_ptr_StackTraceId_8b5b0::new_default_delete_StackTraceId_0(),
        );
    }

    pub unsafe fn didContinue(this: *mut Self) {
        Frontend::resumed(&raw mut (*this).m_frontend);
        Frontend::flush(&raw mut (*this).m_frontend);
    }

    pub unsafe fn breakProgram(this: *mut Self, breakReason: *const String16, mut data: unique_ptr_DictionaryValue) {
        let _data = rt::guard(&raw mut data);
        if !Self::enabled(this) || (*this).m_skipAllPauses || !V8Debugger::canBreakProgram((*this).m_debugger) {
            return;
        }
        let mut currentScheduledReason = vector_b469::new();
        let _currentScheduledReason = rt::guard(&raw mut currentScheduledReason);
        vector_b469::swap(&raw mut currentScheduledReason, &raw mut (*this).m_breakReason);
        Self::pushBreakDetails(this, breakReason, unique_ptr_DictionaryValue::new(&raw mut data));
        let contextGroupId = V8InspectorSessionImpl::contextGroupId((*this).m_session);
        let sessionId = V8InspectorSessionImpl::sessionId((*this).m_session);
        let inspector = (*this).m_inspector;
        V8Debugger::breakProgram((*this).m_debugger, contextGroupId);
        // Check that session and |this| are still around.
        if V8InspectorImpl::sessionById(inspector, contextGroupId, sessionId).is_null() {
            return;
        }
        if !Self::enabled(this) {
            return;
        }
        Self::popBreakDetails(this);
        vector_b469::swap(&raw mut (*this).m_breakReason, &raw mut currentScheduledReason);
        if !vector_b469::empty(&raw const (*this).m_breakReason) {
            V8Debugger::setPauseOnNextCall(
                (*this).m_debugger,
                true,
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
            );
        }
    }

    pub unsafe fn setBreakpointFor(
        this: *mut Self,
        function: Local_Function,
        condition: Local_String_,
        source: V8DebuggerAgentImpl_BreakpointSource,
    ) {
        let mut breakpointId = rt::room!(String16);
        generateBreakpointId(
            &raw mut breakpointId,
            if source as i32 == Self::DebugCommandBreakpointSource as i32 {
                breakpoint_type::kDebugCommand
            } else {
                breakpoint_type::kMonitorCommand
            },
            function,
        );
        let _breakpointId = rt::guard(&raw mut breakpointId);
        if !op_eq___hash_map_iterator_8b84_ref(
            unordered_map_String16_vector_i32::find(
                &raw mut (*this).m_breakpointIdToDebuggerBreakpointIds,
                &raw const breakpointId,
            ),
            unordered_map_String16_vector_i32::end(&raw mut (*this).m_breakpointIdToDebuggerBreakpointIds),
        ) {
            return;
        }
        Self::setBreakpointImpl(this, &raw const breakpointId, function, condition);
    }

    pub unsafe fn removeBreakpointFor(
        this: *mut Self,
        function: Local_Function,
        source: V8DebuggerAgentImpl_BreakpointSource,
    ) {
        let mut breakpointId = rt::room!(String16);
        generateBreakpointId(
            &raw mut breakpointId,
            if source as i32 == Self::DebugCommandBreakpointSource as i32 {
                breakpoint_type::kDebugCommand
            } else {
                breakpoint_type::kMonitorCommand
            },
            function,
        );
        let _breakpointId = rt::guard(&raw mut breakpointId);
        let mut scripts = vector_shared_ptr_V8DebuggerScript::new();
        let _scripts = rt::guard(&raw mut scripts);
        Self::removeBreakpointImpl(this, &raw const breakpointId, &raw const scripts);
    }

    pub unsafe fn reset(this: *mut Self) {
        if !Self::enabled(this) {
            return;
        }
        unordered_map_String16_vector_pair_i32_i32::clear(&raw mut (*this).m_blackboxedPositions);
        Self::resetBlackboxedStateCache(this);
        unordered_map_String16_vector_pair_i32_i32::clear(&raw mut (*this).m_skipList);
        unordered_map_String16_vector_pair_i32_i32::clear(&raw mut (*this).m_enterRanges);
        unordered_map_String16_4913::clear(&raw mut (*this).m_scripts);
        deque_CachedScript::clear(&raw mut (*this).m_cachedScripts);
        (*this).m_cachedScriptSize = 0;
        V8Debugger::allAsyncTasksCanceled((*this).m_debugger);
        unordered_set_String16::clear(&raw mut (*this).m_blackboxedExecutionContexts);
    }

    pub unsafe fn ScriptCollected(this: *mut Self, script: *const V8DebuggerScript) {
        let mut bytecode = vector_u8::new();
        let _bytecode = rt::guard(&raw mut bytecode);
        {
            rt::temp!(t_1, Maybe_vector_u8);
            V8DebuggerScript::getWasmBytecode(t_1.p(), script, usize::MAX);
            __ignore_type::op_assign_bool(ignore_.p(), &Maybe_vector_u8::MoveTo(t_1.live(), &raw mut bytecode))
        };
        {
            let mut cachedScript = rt::room!(V8DebuggerAgentImpl_CachedScript);
            String16::v8_inspector_ctor_String16_ref_58ce5(
                &raw mut cachedScript.scriptId,
                V8DebuggerScript::scriptId(script),
            );
            V8DebuggerScript::source(&raw mut cachedScript.source, script, 0, (2147483647u32 * 2 + 1) as usize);
            cachedScript.bytecode = vector_u8::new_vector_u8_ref(&raw mut bytecode);
            let _cachedScript = rt::guard(&raw mut cachedScript);
            let v_2 = V8DebuggerAgentImpl_CachedScript::size(&raw const cachedScript);
            (*this).m_cachedScriptSize = (*this).m_cachedScriptSize.wrapping_add(v_2);
            deque_CachedScript::push_back(&raw mut (*this).m_cachedScripts, &raw mut cachedScript);
            unordered_map_String16_4913::erase(&raw mut (*this).m_scripts, V8DebuggerScript::scriptId(script));
        }
        while (*this).m_cachedScriptSize > (*this).m_maxScriptCacheSize {
            let mut cachedScript: *const V8DebuggerAgentImpl_CachedScript =
                deque_CachedScript::front(&raw mut (*this).m_cachedScripts);
            let v_3 = V8DebuggerAgentImpl_CachedScript::size(cachedScript);
            (*this).m_cachedScriptSize = (*this).m_cachedScriptSize.wrapping_sub(v_3);
            deque_CachedScript::pop_front(&raw mut (*this).m_cachedScripts);
        }
    }

    pub unsafe fn getScriptById(
        this: *mut Self,
        scriptId: *const String16,
        p2: *const DisallowGarbageCollectionScope,
    ) -> *mut V8DebuggerScript {
        let it = unordered_map_String16_4913::find(&raw mut (*this).m_scripts, scriptId);
        if op_eq___hash_map_iterator_b1e8_ref(it, unordered_map_String16_4913::end(&raw mut (*this).m_scripts)) {
            return std::ptr::null_mut::<V8DebuggerScript>();
        }
        (*it.op_arrow()).second.get()
    }

    pub unsafe fn processLocationRanges(
        ret: *mut DispatchResponse,
        this: *mut Self,
        ranges: *mut vector_unique_ptr_LocationRange,
        result: *mut unordered_map_String16_vector_pair_i32_i32,
    ) {
        let mut skipListInit = unordered_map_String16_vector_pair_i32_i32::new();
        let _skipListInit = rt::guard(&raw mut skipListInit);
        for range in rt::each(
            vector_unique_ptr_LocationRange::begin(ranges).__i_,
            vector_unique_ptr_LocationRange::end(ranges).__i_,
        ) {
            let start = LocationRange::getStart((*range).op_arrow());
            let end = LocationRange::getEnd((*range).op_arrow());
            let mut scriptId = rt::room!(String16);
            LocationRange::getScriptId(&raw mut scriptId, (*range).op_arrow());
            let _scriptId = rt::guard(&raw mut scriptId);
            let it = unordered_map_String16_4913::find(&raw mut (*this).m_scripts, &raw const scriptId);
            if op_eq___hash_map_iterator_b1e8_ref(it, unordered_map_String16_4913::end(&raw mut (*this).m_scripts)) {
                {
                    rt::temp!(t_1, string);
                    string::ctor_0(t_1.p(), c"No script with passed id.".as_ptr(), rt::zeroed!(allocator_i8));
                    DispatchResponse::ServerError(ret, t_1.live());
                }
                return;
            }
            isValidPosition(ret, start);
            let _res = rt::guard(ret);
            if DispatchResponse::IsError(ret) {
                _res.forget();
                return;
            }
            {
                rt::temp!(t_2, DispatchResponse);
                isValidPosition(t_2.p(), end);
                DispatchResponse::op_assign(ret, t_2.live())
            };
            if DispatchResponse::IsError(ret) {
                _res.forget();
                return;
            }
            vector_pair_i32_i32::emplace_back_i32_i32(
                unordered_map_String16_vector_pair_i32_i32::op_index(&raw mut skipListInit, &raw const scriptId),
                &mut ScriptPosition::getLineNumber(start),
                &mut ScriptPosition::getColumnNumber(start),
            );
            vector_pair_i32_i32::emplace_back_i32_i32(
                unordered_map_String16_vector_pair_i32_i32::op_index(&raw mut skipListInit, &raw const scriptId),
                &mut ScriptPosition::getLineNumber(end),
                &mut ScriptPosition::getColumnNumber(end),
            );
        }
        // Verify that the skipList is sorted, and that all ranges
        // are properly defined (start comes before end).
        let mut begin_2 = unordered_map_String16_vector_pair_i32_i32::begin(&raw mut skipListInit);
        let end_2 = unordered_map_String16_vector_pair_i32_i32::end(&raw mut skipListInit);
        while !op_eq___hash_map_iterator_e671_ref(begin_2, end_2) {
            {
                let skipListPair: *const pair_const_String16_011b = begin_2.op_deref();
                isValidRangeOfPositions(ret, &raw const (*skipListPair).second);
                let _res_2 = rt::guard(ret);
                if DispatchResponse::IsError(ret) {
                    _res_2.forget();
                    return;
                }
            }
            __hash_map_iterator_e671::op_inc(&raw mut begin_2);
        }
        unordered_map_String16_vector_pair_i32_i32::op_assign(result, &raw mut skipListInit);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn stop(this: *mut Self) {
        {
            rt::temp!(t_1, DispatchResponse);
            Self::disable(t_1.p(), this);
            t_1.live()
        };
        (*this).m_enableState = Self::kStopping;
    }
}

pub type BreakpointType = i32;
pub mod breakpoint_type {
    pub const kByUrl: i32 = 1;
    pub const kByUrlRegex: i32 = 2;
    pub const kByScriptHash: i32 = 3;
    pub const kByScriptId: i32 = 4;
    pub const kDebugCommand: i32 = 5;
    pub const kMonitorCommand: i32 = 6;
    pub const kBreakpointAtEntry: i32 = 7;
    pub const kInstrumentationBreakpoint: i32 = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerAgentImpl {
    pub base: Backend,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_debugger: *mut V8Debugger,
    pub m_session: *mut V8InspectorSessionImpl,
    pub m_enableState: V8DebuggerAgentImpl_EnableState,
    pub m_state: *mut DictionaryValue,
    pub m_frontend: Frontend,
    pub m_isolate: *mut Isolate,
    pub m_scripts: unordered_map_String16_4913,
    pub m_breakpointIdToDebuggerBreakpointIds: unordered_map_String16_vector_i32,
    pub m_debuggerBreakpointIdToBreakpointId: unordered_map_i32_String16,
    pub m_wasmDisassemblies: map_String16_0b86,
    pub m_nextWasmDisassemblyStreamId: usize,
    pub m_maxScriptCacheSize: usize,
    pub m_cachedScriptSize: usize,
    pub m_cachedScripts: deque_CachedScript,
    pub m_breakReason: vector_b469,
    pub m_skipAllPauses: bool,
    pub m_skipAllPausesFromEmbedder: bool,
    pub m_breakpointsActive: bool,
    pub m_instrumentationFinished: bool,
    pub m_skipAnonymousScripts: bool,
    pub m_blackboxPattern: unique_ptr_V8Regex,
    pub m_blackboxedPositions: unordered_map_String16_vector_pair_i32_i32,
    pub m_skipList: unordered_map_String16_vector_pair_i32_i32,
    pub m_enterRanges: unordered_map_String16_vector_pair_i32_i32,
    pub m_blackboxedExecutionContexts: unordered_set_String16,
    pub m_urlBreakpoints: map_String16_BreakpointInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerAgentImpl_vtable {
    pub destroy: unsafe fn(*mut V8DebuggerAgentImpl),
    pub delete: unsafe fn(*mut V8DebuggerAgentImpl),
    pub continueToLocation: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize, *mut optional_String16),
    pub disable: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl),
    pub enable: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, optional_f64, *mut String16),
    pub evaluateOnCallFrame: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *const String16,
        *mut optional_String16,
        u16,
        u16,
        u16,
        u16,
        u16,
        optional_f64,
        usize,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
        *mut unique_ptr_ExceptionDetails,
    ),
    pub getPossibleBreakpoints: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        usize,
        usize,
        u16,
        *mut unique_ptr_vector_unique_ptr_BreakLocation,
    ),
    pub getScriptSource: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *mut String16,
        *mut optional_Binary,
    ),
    pub disassembleWasmModule: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *mut optional_String16,
        *mut i32,
        *mut unique_ptr_vector_i32,
        *mut unique_ptr_WasmDisassemblyChunk,
    ),
    pub nextWasmDisassemblyChunk: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *mut unique_ptr_WasmDisassemblyChunk,
    ),
    pub getWasmBytecode: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16, *mut Binary),
    pub getStackTrace:
        unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize, *mut __Cr_unique_ptr_StackTrace_d8333),
    pub pause: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl),
    pub pauseOnAsyncCall: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize),
    pub removeBreakpoint: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16),
    pub restartFrame: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *mut optional_String16,
        *mut __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100,
        *mut __Cr_unique_ptr_StackTrace_d8333,
        *mut __Cr_unique_ptr_StackTraceId_8b5b0,
    ),
    pub resume: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, u16),
    pub searchInContent: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *const String16,
        u16,
        u16,
        *mut unique_ptr_vector_unique_ptr_SearchMatch,
    ),
    pub setAsyncCallStackDepth: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, i32),
    pub setBlackboxExecutionContexts: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize),
    pub setBlackboxPatterns: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize, u16),
    pub setBlackboxedRanges: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16, usize),
    pub setBreakpoint: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        usize,
        *mut optional_String16,
        *mut String16,
        *mut unique_ptr_Location,
    ),
    pub setInstrumentationBreakpoint:
        unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16, *mut String16),
    pub setBreakpointByUrl: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        i32,
        *mut optional_String16,
        *mut optional_String16,
        *mut optional_String16,
        usize,
        *mut optional_String16,
        *const String16,
        *mut String16,
        *mut unique_ptr_vector_unique_ptr_Location,
    ),
    pub setBreakpointOnFunctionCall: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *mut optional_String16,
        *mut String16,
    ),
    pub setBreakpointsActive: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, bool),
    pub setPauseOnExceptions: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, *const String16),
    pub setReturnValue: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize),
    pub setScriptSource: unsafe fn(
        *mut DispatchResponse,
        *mut V8DebuggerAgentImpl,
        *const String16,
        *const String16,
        u16,
        u16,
        *mut __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100,
        *mut optional_bool,
        *mut __Cr_unique_ptr_StackTrace_d8333,
        *mut __Cr_unique_ptr_StackTraceId_8b5b0,
        *mut String16,
        *mut unique_ptr_ExceptionDetails,
    ),
    pub setSkipAllPauses: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, bool),
    pub setVariableValue:
        unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, i32, *const String16, usize, *const String16),
    pub stepInto: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, u16, usize),
    pub stepOut: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl),
    pub stepOver: unsafe fn(*mut DispatchResponse, *mut V8DebuggerAgentImpl, usize, usize),
}

pub static V8DebuggerAgentImpl_VTABLE: rt::Const<(rt::VTable<V8DebuggerAgentImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8DebuggerAgentImpl_vtable {
            destroy: V8DebuggerAgentImpl::dtor,
            delete: |p0| unsafe {
                V8DebuggerAgentImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            continueToLocation: |p0, p1, p2, p3| unsafe {
                V8DebuggerAgentImpl::continueToLocation(p0, p1, rt::same_bytes(p2), p3)
            },
            disable: V8DebuggerAgentImpl::disable,
            enable: V8DebuggerAgentImpl::enable,
            evaluateOnCallFrame: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13| unsafe {
                V8DebuggerAgentImpl::evaluateOnCallFrame(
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
            getPossibleBreakpoints: |p0, p1, p2, p3, p4, p5| unsafe {
                V8DebuggerAgentImpl::getPossibleBreakpoints(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    p5,
                )
            },
            getScriptSource: V8DebuggerAgentImpl::getScriptSource,
            disassembleWasmModule: V8DebuggerAgentImpl::disassembleWasmModule,
            nextWasmDisassemblyChunk: V8DebuggerAgentImpl::nextWasmDisassemblyChunk,
            getWasmBytecode: V8DebuggerAgentImpl::getWasmBytecode,
            getStackTrace: |p0, p1, p2, p3| unsafe {
                V8DebuggerAgentImpl::getStackTrace(p0, p1, rt::same_bytes(p2), p3)
            },
            pause: V8DebuggerAgentImpl::pause,
            pauseOnAsyncCall: |p0, p1, p2| unsafe { V8DebuggerAgentImpl::pauseOnAsyncCall(p0, p1, rt::same_bytes(p2)) },
            removeBreakpoint: V8DebuggerAgentImpl::removeBreakpoint,
            restartFrame: V8DebuggerAgentImpl::restartFrame,
            resume: |p0, p1, p2| unsafe { V8DebuggerAgentImpl::resume(p0, p1, rt::same_bytes(p2)) },
            searchInContent: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                V8DebuggerAgentImpl::searchInContent(p0, p1, p2, p3, rt::same_bytes(p4), rt::same_bytes(p5), p6)
            },
            setAsyncCallStackDepth: V8DebuggerAgentImpl::setAsyncCallStackDepth,
            setBlackboxExecutionContexts: |p0, p1, p2| unsafe {
                V8DebuggerAgentImpl::setBlackboxExecutionContexts(p0, p1, rt::same_bytes(p2))
            },
            setBlackboxPatterns: |p0, p1, p2, p3| unsafe {
                V8DebuggerAgentImpl::setBlackboxPatterns(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3))
            },
            setBlackboxedRanges: |p0, p1, p2, p3| unsafe {
                V8DebuggerAgentImpl::setBlackboxedRanges(p0, p1, p2, rt::same_bytes(p3))
            },
            setBreakpoint: |p0, p1, p2, p3, p4, p5| unsafe {
                V8DebuggerAgentImpl::setBreakpoint(p0, p1, rt::same_bytes(p2), p3, p4, p5)
            },
            setInstrumentationBreakpoint: V8DebuggerAgentImpl::setInstrumentationBreakpoint,
            setBreakpointByUrl: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10| unsafe {
                V8DebuggerAgentImpl::setBreakpointByUrl(p0, p1, p2, p3, p4, p5, rt::same_bytes(p6), p7, p8, p9, p10)
            },
            setBreakpointOnFunctionCall: V8DebuggerAgentImpl::setBreakpointOnFunctionCall,
            setBreakpointsActive: V8DebuggerAgentImpl::setBreakpointsActive,
            setPauseOnExceptions: V8DebuggerAgentImpl::setPauseOnExceptions,
            setReturnValue: |p0, p1, p2| unsafe { V8DebuggerAgentImpl::setReturnValue(p0, p1, rt::same_bytes(p2)) },
            setScriptSource: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11| unsafe {
                V8DebuggerAgentImpl::setScriptSource(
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
            setSkipAllPauses: V8DebuggerAgentImpl::setSkipAllPauses,
            setVariableValue: |p0, p1, p2, p3, p4, p5| unsafe {
                V8DebuggerAgentImpl::setVariableValue(p0, p1, p2, p3, rt::same_bytes(p4), p5)
            },
            stepInto: |p0, p1, p2, p3| unsafe {
                V8DebuggerAgentImpl::stepInto(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3))
            },
            stepOut: V8DebuggerAgentImpl::stepOut,
            stepOver: |p0, p1, p2, p3| unsafe {
                V8DebuggerAgentImpl::stepOver(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },));

pub type V8DebuggerAgentImpl_BreakpointSource = u32;
impl V8DebuggerAgentImpl {
    pub const UserBreakpointSource: V8DebuggerAgentImpl_BreakpointSource = 0;
    pub const DebugCommandBreakpointSource: V8DebuggerAgentImpl_BreakpointSource = 1;
    pub const MonitorCommandBreakpointSource: V8DebuggerAgentImpl_BreakpointSource = 2;

    #[inline]
    pub unsafe fn enabled(this: *const Self) -> bool { (*this).m_enableState as i32 == Self::kEnabled as i32 }

    #[inline]
    pub unsafe fn instrumentationFinished(this: *mut Self) -> bool { (*this).m_instrumentationFinished }
}

pub type V8DebuggerAgentImpl_EnableState = u32;
impl V8DebuggerAgentImpl {
    pub const kDisabled: V8DebuggerAgentImpl_EnableState = 0;
    pub const kEnabled: V8DebuggerAgentImpl_EnableState = 1;
    pub const kStopping: V8DebuggerAgentImpl_EnableState = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerAgentImpl_CachedScript {
    pub scriptId: String16,
    pub source: String16,
    pub bytecode: vector_u8,
}

impl rt::Destroy for V8DebuggerAgentImpl_CachedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8DebuggerAgentImpl_CachedScript) { V8DebuggerAgentImpl_CachedScript::dtor(this) }
}

impl V8DebuggerAgentImpl_CachedScript {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        String16::v8_inspector_ctor_String16_ref_63135(&raw mut (*this).scriptId, &raw mut (*p1).scriptId);
        String16::v8_inspector_ctor_String16_ref_63135(&raw mut (*this).source, &raw mut (*p1).source);
        (*this).bytecode = vector_u8::new_vector_u8_ref(&raw mut (*p1).bytecode);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_u8::dtor(&raw mut (*this).bytecode);
        String16::dtor(&raw mut (*this).source);
        String16::dtor(&raw mut (*this).scriptId);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        String16::length(&raw const (*this).source)
            .wrapping_mul(size_of::<u16>())
            .wrapping_add(vector_u8::size(&raw const (*this).bytecode))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerAgentImpl_BreakpointInfo {
    pub line_number: i32,
    pub column_number: optional_i32,
    pub breakpoint_type: BreakpointType,
    pub selector: String16,
    pub condition: String16,
}

impl rt::Destroy for V8DebuggerAgentImpl_BreakpointInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8DebuggerAgentImpl_BreakpointInfo) { V8DebuggerAgentImpl_BreakpointInfo::dtor(this) }
}

impl V8DebuggerAgentImpl_BreakpointInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).column_number = optional_i32::__Cr_new_c1160();
        String16::ctor(&raw mut (*this).selector);
        String16::ctor(&raw mut (*this).condition);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).line_number = (*p1).line_number;
        (*this).column_number = (*p1).column_number;
        (*this).breakpoint_type = (*p1).breakpoint_type;
        String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*this).selector, &raw mut (*p1).selector);
        String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*this).condition, &raw mut (*p1).condition);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String16::dtor(&raw mut (*this).condition);
        String16::dtor(&raw mut (*this).selector);
    }
}
