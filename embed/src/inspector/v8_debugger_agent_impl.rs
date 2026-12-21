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
        let object = self.m_inspector.client();
        if !((*object.cast::<Ptr<V8InspectorClientVtable>>()).can_execute_scripts)(
            object.raw(),
            self.m_session.context_group_id(),
        ) {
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

    pub unsafe fn restore(&self) {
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
        let object = self.m_inspector.client();
        if !((*object.cast::<Ptr<V8InspectorClientVtable>>()).can_execute_scripts)(
            object.raw(),
            self.m_session.context_group_id(),
        ) {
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
}

impl V8DebuggerAgentImpl {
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
        rt::scoped!(unique_ptr<StackTrace, default_delete<StackTrace>>, stack_trace = if stack.to_bool() && !{
            let object = stack.arrow();
            ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).is_empty)(object.raw())
        } { stack.build_inspector_object_impl_with_max_async_depth(self.m_debugger, 0) } else { unique_ptr::<StackTrace, default_delete<StackTrace>>::from_ptrrtcvoid(Ptr::null()) });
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
}
