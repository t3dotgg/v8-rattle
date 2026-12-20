// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger-agent-impl.cc, src/inspector/v8-debugger-agent-impl.h
// What libv8.so has in another form than src/inspector/v8_debugger_agent_impl.rs, or alone.

use super::*;
use crate::include::v8_inspector::V8InspectorClientVtable;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImplVtable;

impl V8DebuggerAgentImpl {
    /// Part of the protocol.
    pub unsafe fn enable(
        ret: *mut DispatchResponse,
        this: *mut Self,
        max_scripts_cache_size: optional<f64>,
        out_debugger_id: *mut String16,
    ) {
        if matches!((*this).m_enable_state, EnableState::Stopping) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Debugger is stopping".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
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
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Script execution is prohibited".as_ptr(), rt::zeroed!(allocator<i8>)))
                    .0,
            );
            return;
        }
        Self::enable_impl(this);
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
        rt::scoped!(String16, blackbox_pattern = String16::new());
        if {
            rt::temp!(t, String16);
            DictionaryValue::get_string(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), BLACKBOX_PATTERN.p() as *const i8);
                    t.live()
                },
                &raw mut blackbox_pattern,
            )
        } {
            {
                rt::temp!(t, DispatchResponse);
                Self::set_blackbox_pattern(t.p(), this, &raw const blackbox_pattern);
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
}

impl V8DebuggerAgentImpl {
    pub unsafe fn did_parse_source(
        this: *mut Self,
        mut script: unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>,
    ) {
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
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, execution_context_aux_data = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new());
        if inspected.to_bool() {
            // Script reused between different groups/sessions can have a stale
            // execution context id.
            let mut aux = rt::room!(String16);
            InspectedContext::aux_data(&raw mut aux, inspected.arrow());
            let _aux = rt::guard(&raw mut aux);
            rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
            convert_json_to_cbor_u16(
                span::<u16, *const u16>::with_first(
                    String16::characters16(&raw const aux),
                    String16::length(&raw const aux),
                ),
                &raw mut cbor,
            );
            unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::assign_move::<(), (), ()>(
                &raw mut execution_context_aux_data,
                &mut rt::scoped(DictionaryValue::cast_unique_ptr(Protocol::Value::parse_binary(
                    vector::<u8, allocator<u8>>::data_mut(&raw mut cbor),
                    vector::<u8, allocator<u8>>::size(&raw const cbor),
                )))
                .0,
            );
        }
        let mut has_source_url_comment = V8DebuggerScript::has_source_url_comment(script.arrow());
        let mut is_module = V8DebuggerScript::is_module(script.arrow());
        rt::scoped!(String16, script_id = String16::new_copy(V8DebuggerScript::script_id(script.arrow())));
        rt::scoped!(String16, script_url = String16::new_copy(V8DebuggerScript::source_url(script.arrow())));
        rt::scoped!(String16, embedder_name = String16::new_copy(V8DebuggerScript::embedder_name(script.arrow())));
        rt::object!(String16, script_language = get_script_language(script.deref()));
        let mut code_offset = optional::<i32>::new_2();
        rt::scoped!(unique_ptr<VectorDebugSymbols, default_delete<VectorDebugSymbols>>, debug_symbols = unique_ptr::<VectorDebugSymbols, default_delete<VectorDebugSymbols>>::new());
        if matches!(V8DebuggerScript::get_language(script.arrow()), V8DebuggerScriptLanguage::WebAssembly) {
            code_offset = optional::<i32>::from_v(V8DebuggerScript::code_offset(script.arrow()));
            get_debug_symbols(script.deref(), &raw mut debug_symbols);
        }
        <shared_ptr<V8DebuggerScript>>::assign_unique_ptr::<
            unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>,
            default_delete<V8DebuggerScript>,
        >(
            UnorderedMapV8DebuggerScript::index_copy(&raw mut (*this).m_scripts, &raw const script_id), &raw mut script
        );
        let script_iterator = UnorderedMapV8DebuggerScript::find_mut(&raw mut (*this).m_scripts, &raw const script_id);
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
        rt::scoped!(
            OptionalString16,
            source_map_url_param = OptionalString16::from_v_3(V8DebuggerScript::source_mapping_url(script_ref))
        );
        let has_source_url_param =
            if has_source_url_comment { &raw mut has_source_url_comment } else { std::ptr::null_mut::<bool>() }
                as *const bool;
        let is_module_param = if is_module { &raw mut is_module } else { std::ptr::null_mut::<bool>() } as *const bool;
        rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, stack = V8StackTraceImpl::capture(V8InspectorImpl::debugger((*this).m_inspector), 1));
        rt::scoped!(unique_ptr<StackTrace, default_delete<StackTrace>>, stack_trace = if stack.to_bool() && !{
            let object = stack.arrow() as *const V8StackTraceImpl;
            ((**(object as *const *const V8StackTraceImplVtable)).is_empty)(object)
        } { V8StackTraceImpl::build_inspector_object_impl_with_max_async_depth(stack.arrow(), (*this).m_debugger, 0) } else { unique_ptr::<StackTrace, default_delete<StackTrace>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()) });
        if V8DebuggerScript::had_compile_error(script_ref) {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, OptionalString16);
                rt::temp!(t_3, OptionalString16);
                rt::temp!(t_4, OptionalString16);
                Frontend::script_failed_to_parse(
                    &raw mut (*this).m_frontend,
                    &raw const script_id,
                    &raw const script_url,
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
                    unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new_move(
                        &raw mut execution_context_aux_data,
                    ),
                    {
                        OptionalString16::construct_move(t_2.p(), &raw mut source_map_url_param);
                        t_2.live()
                    },
                    optional::<bool>::from_v_bool_ptr(has_source_url_param),
                    optional::<bool>::from_v_bool_ptr(is_module_param),
                    optional::<i32>::from_v(V8DebuggerScript::length(script_ref)),
                    unique_ptr::<StackTrace, default_delete<StackTrace>>::new_move(&raw mut stack_trace),
                    code_offset,
                    {
                        *t_3.p() = OptionalString16::from_v(script_language);
                        t_3.live()
                    },
                    {
                        *t_4.p() = OptionalString16::from_v_ref(&raw mut embedder_name);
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
        let mut begin = MapBreakpointInfo::begin_mut(&raw mut (*this).m_url_breakpoints);
        let end = MapBreakpointInfo::end_mut(&raw mut (*this).m_url_breakpoints);
        while ne::<String16, BreakpointInfo, TreeNodeBreakpointInfo>(begin, end) {
            'next: {
                let pair = MapIteratorBreakpointInfo::deref(&raw const begin) as *const pair<String16, BreakpointInfo>;
                let breakpoint_id = &raw const (*pair).first;
                let info = &raw const (*pair).second;
                rt::scoped!(
                    Matcher,
                    matcher = Matcher::new((*this).m_inspector, (*info).breakpoint_type, &raw const (*info).selector)
                );
                if !Matcher::matches(&raw mut matcher, script_ref) {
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
                rt::scoped!(unique_ptr<Location, default_delete<Location>>, location = Self::set_breakpoint_impl_string16(this, breakpoint_id, &raw const script_id, &raw const (*info).condition, line_number, column_number));
                if location.to_bool() {
                    MapLocation::emplace::<
                        *const String16,
                        *mut unique_ptr<Location, default_delete<Location>>,
                        __tree_node<ValueTypeLocation, PairString16ConstLocation>,
                        *const String16,
                        unique_ptr<Location, default_delete<Location>>,
                        (),
                    >(resolved_breakpoints, breakpoint_id, &raw mut location);
                }
            }
            MapIteratorBreakpointInfo::inc(&raw mut begin);
        }
        rt::scoped!(unique_ptr<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>>, resolved_breakpoint_objects = if !MapLocation::empty(resolved_breakpoints) { make_unique::<VectorResolvedBreakpoint, unique_ptr<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>>>(VectorResolvedBreakpoint::new()) } else { unique_ptr::<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()) });
        let mut begin_2 = MapLocation::begin_mut(resolved_breakpoints);
        let end_2 = MapLocation::end_mut(resolved_breakpoints);
        while ne::<
            String16,
            unique_ptr<Location, default_delete<Location>>,
            __tree_node<ValueTypeLocation, PairString16ConstLocation>,
        >(begin_2, end_2)
        {
            let pair = MapIteratorLocation::deref(&raw const begin_2) as *const PairString16ConstLocation;
            VectorResolvedBreakpoint::emplace_back_10::<
                *mut unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>,
            >(
                resolved_breakpoint_objects.arrow(),
                &mut rt::scoped(ResolvedBreakpointBuilder::<6>::build(ResolvedBreakpointBuilder::<2>::set_location(
                    ResolvedBreakpointBuilder::<0>::set_breakpoint_id(
                        &mut rt::scoped(ResolvedBreakpoint::create()).0,
                        &raw const (*pair).first,
                    ),
                    ProtocolObject::<Location>::clone((*pair).second.arrow() as *const ProtocolObject<Location>),
                )))
                .0,
            );
            MapIteratorLocation::inc(&raw mut begin_2);
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, OptionalString16);
            rt::temp!(t_3, OptionalString16);
            rt::temp!(t_4, OptionalString16);
            Frontend::script_parsed(
                &raw mut (*this).m_frontend,
                &raw const script_id,
                &raw const script_url,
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
                unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new_move(
                    &raw mut execution_context_aux_data,
                ),
                optional::<bool>::from_v(/* isLiveEdit */ false),
                {
                    OptionalString16::construct_move(t_2.p(), &raw mut source_map_url_param);
                    t_2.live()
                },
                optional::<bool>::from_v_bool_ptr(has_source_url_param),
                optional::<bool>::from_v_bool_ptr(is_module_param),
                optional::<i32>::from_v(V8DebuggerScript::length(script_ref)),
                unique_ptr::<StackTrace, default_delete<StackTrace>>::new_move(&raw mut stack_trace),
                code_offset,
                {
                    *t_3.p() = OptionalString16::from_v(script_language);
                    t_3.live()
                },
                unique_ptr::<VectorDebugSymbols, default_delete<VectorDebugSymbols>>::new_move(&raw mut debug_symbols),
                {
                    *t_4.p() = OptionalString16::from_v_ref(&raw mut embedder_name);
                    t_4.live()
                },
                unique_ptr::<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>>::new_move(
                    &raw mut resolved_breakpoint_objects,
                ),
            );
        }
        let mut begin_3 = MapLocation::begin_mut(resolved_breakpoints);
        let end_3 = MapLocation::end_mut(resolved_breakpoints);
        while ne::<
            String16,
            unique_ptr<Location, default_delete<Location>>,
            __tree_node<ValueTypeLocation, PairString16ConstLocation>,
        >(begin_3, end_3)
        {
            let pair = MapIteratorLocation::deref(&raw const begin_3);
            Frontend::breakpoint_resolved(
                &raw mut (*this).m_frontend,
                &raw const (*pair).first,
                unique_ptr::<Location, default_delete<Location>>::new_move(&raw mut (*pair).second),
            );
            MapIteratorLocation::inc(&raw mut begin_3);
        }
        Self::set_script_instrumentation_breakpoint_if_needed(this, script_ref);
    }
}
