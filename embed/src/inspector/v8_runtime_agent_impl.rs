//
// Copyright (C) 2011 Google Inc. All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From src/inspector/v8-runtime-agent-impl.cc, src/inspector/v8-runtime-agent-impl.h
// What libv8.so has in another form than src/inspector/v8_runtime_agent_impl.rs, or alone.

use super::*;
use crate::include::v8_inspector::V8InspectorClientVtable;
use crate::lib::functional::__policy_func;
use crate::src::inspector::v8_inspector_impl::V8InspectorImplVtable;

pub unsafe fn ensure_context(
    ret: *mut DispatchResponse,
    inspector: *mut V8InspectorImpl,
    context_group_id: i32,
    mut execution_context_id: optional<i32>,
    unique_context_id: *mut OptionalString16,
    context_id: *mut i32,
) {
    if execution_context_id.base.base.base.base.base.has_value() {
        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
            &raw const (*unique_context_id).base.base.base.base.base,
        ) {
            DispatchResponse::invalid_params(
                ret,
                &mut rt::scoped(string::with_value(
                    c"contextId and uniqueContextId are mutually exclusive".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        *context_id = *optional::value_mut(&raw mut execution_context_id);
    } else if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
        &raw const (*unique_context_id).base.base.base.base.base,
    ) {
        rt::local!(unique_id = V8DebuggerId::construct_from_string16(OptionalString16::value_mut(unique_context_id)));
        if !V8DebuggerId::is_valid(unique_id) {
            DispatchResponse::invalid_params(
                ret,
                &mut rt::scoped(string::with_value(c"invalid uniqueContextId".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        let id = V8InspectorImpl::resolve_unique_context_id(inspector, *unique_id);
        if id == 0 {
            DispatchResponse::invalid_params(
                ret,
                &mut rt::scoped(string::with_value(c"uniqueContextId not found".as_ptr(), rt::zeroed!(allocator<i8>)))
                    .0,
            );
            return;
        }
        *context_id = id;
    } else {
        let _handles = rt::scoped(HandleScope::new(V8InspectorImpl::isolate(inspector)));
        let object = V8InspectorImpl::client(inspector);
        let default_context: Local<Context> = rt::same_bytes(((**(object as *const *const V8InspectorClientVtable))
            .ensure_default_context_in_group)(
            object, context_group_id
        ));
        if default_context.base.base.is_empty() {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_value(
                    c"Cannot find default execution context".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        *context_id = InspectedContext::context_id_with_context(default_context);
    }
    DispatchResponse::success(ret);
}

impl V8RuntimeAgentImpl {
    pub unsafe fn run_if_waiting_for_debugger(ret: *mut DispatchResponse, this: *mut Self) {
        if (*this).m_debugger_barrier.to_bool() {
            shared_ptr::reset(&raw mut (*this).m_debugger_barrier);
            DispatchResponse::success(ret);
            return;
        }
        // TODO(chromium:1352175): the below is provisional until client-side changes
        // land. The call should come through the barrier only once client properly
        // communicates whether the session is waiting for debugger.
        let object = V8InspectorImpl::client((*this).m_inspector);
        ((**(object as *const *const V8InspectorClientVtable)).run_if_waiting_for_debugger)(
            object,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_isolate_id(ret: *mut DispatchResponse, this: *mut Self, out_isolate_id: *mut String16) {
        if !matches!(V8InspectorSessionImpl::client_trust_level((*this).m_session), ClientTrustLevel::FullyTrusted) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_value(
                    c"Runtime.getIsolateId is not allowed for untrusted clients".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        rt::local!(buf, [i8; 40]);
        rt::snprintf(
            buf as *mut i8,
            rt::len(buf),
            c"%lx".as_ptr(),
            rt::va!(((**((*this).m_inspector as *const *const V8InspectorImplVtable)).isolate_id)((*this).m_inspector)),
        );
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), buf as *const i8);
            String16::assign_move(out_isolate_id, t.live());
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn terminate_execution(
        this: *mut Self,
        mut callback: unique_ptr<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>,
    ) {
        let _callback = rt::guard(&raw mut callback);
        if !matches!(V8InspectorSessionImpl::client_trust_level((*this).m_session), ClientTrustLevel::FullyTrusted) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, DispatchResponse);
                TerminateExecutionCallbackImpl::send_failure(
                    callback.arrow() as *mut TerminateExecutionCallbackImpl,
                    {
                        DispatchResponse::server_error(t_2.p(), {
                            *t.p() = string::with_value(
                                c"Runtime.terminateExecution is not allowed for untrusted clients".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        });
                        t_2.live()
                    },
                );
            }
            return;
        }
        let _handles = rt::scoped(HandleScope::new(V8InspectorImpl::isolate((*this).m_inspector)));
        let object = V8InspectorImpl::client((*this).m_inspector);
        let default_context: Local<Context> = rt::same_bytes(((**(object as *const *const V8InspectorClientVtable))
            .ensure_default_context_in_group)(
            object,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        ));
        V8Debugger::terminate_execution(
            V8InspectorImpl::debugger((*this).m_inspector),
            default_context,
            unique_ptr::new_move(&raw mut callback),
        );
    }
}

impl V8RuntimeAgentImpl {
    pub unsafe fn add_binding_string16(
        ret: *mut DispatchResponse,
        this: *mut Self,
        name: *const String16,
        mut execution_context_id: optional<i32>,
        execution_context_name: *mut OptionalString16,
    ) {
        if execution_context_id.base.base.base.base.base.has_value()
            && __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
                &raw const (*execution_context_name).base.base.base.base.base,
            )
        {
            DispatchResponse::invalid_params(
                ret,
                &mut rt::scoped(string::with_value(
                    c"executionContextName is mutually exclusive with executionContextId".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        if execution_context_id.base.base.base.base.base.has_value() {
            let context_id = *optional::value_mut(&raw mut execution_context_id);
            rt::scoped!(
                shared_ptr<InspectedContext>,
                context = V8InspectorImpl::get_context_with_context_id(
                    (*this).m_inspector,
                    V8InspectorSessionImpl::context_group_id((*this).m_session),
                    context_id
                )
            );
            if !context.to_bool() {
                DispatchResponse::invalid_params(
                    ret,
                    &mut rt::scoped(string::with_value(
                        c"Cannot find execution context with given executionContextId".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                return;
            }
            Self::add_binding(this, context.get(), name);
            DispatchResponse::success(ret);
            return;
        }
        // * The persisting of bindings with by context name is required, as a new
        // context with the same name can be created later on, and we need to expose
        // the bindings in that new context.
        // * The persisting of global bindings is required, as global bindings need to
        // be applied for each new context.
        // * There is no need in persisting bindings by context id, as it is
        // guaranteed that a context with the same id will not be created later on, so
        // the bindings will never be applied in that context.
        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
            &raw const (*execution_context_name).base.base.base.base.base,
        ) {
            let context_bindings: *mut DictionaryValue = {
                rt::temp!(t, String16);
                get_or_create_dictionary((*this).m_state, {
                    String16::construct_from_str(t.p(), CONTEXT_BINDINGS.p() as *const i8);
                    t.live()
                })
            };
            let bindings =
                get_or_create_dictionary(context_bindings, OptionalString16::value_mut(execution_context_name));
            DictionaryValue::set_boolean(bindings, name, true);
        } else {
            let global_bindings: *mut DictionaryValue = {
                rt::temp!(t, String16);
                get_or_create_dictionary((*this).m_state, {
                    String16::construct_from_str(t.p(), GLOBAL_BINDINGS.p() as *const i8);
                    t.live()
                })
            };
            DictionaryValue::set_boolean(global_bindings, name, true);
        }
        {
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut InspectedContext)>>);
            V8InspectorImpl::for_each_context(
                (*this).m_inspector,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
                {
                    function::<__policy_func<unsafe fn(*const __policy_storage, *mut InspectedContext)>>::construct(
                        t.p(),
                        AddBindingClosure { name, execution_context_name, this_: this },
                    );
                    t.live()
                },
            );
        }
        DispatchResponse::success(ret);
    }
}

impl V8RuntimeAgentImpl {
    pub unsafe extern "C" fn binding_callback_c(p0: *const FunctionCallbackInfo<Value>) { Self::binding_callback(p0) }

    pub unsafe fn binding_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_string(Local::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            Isolate::throw_error::<49, _>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Invalid arguments: should be exactly one string.\0"),
            );
            return;
        }
        let inspector = get_inspector(isolate) as *mut V8InspectorImpl;
        let mut context_id = InspectedContext::context_id_with_context(Isolate::get_current_context(isolate));
        let context_group_id = V8InspectorImpl::context_group_id_i32(inspector, context_id);
        rt::object!(
            String16,
            name = to_protocol_string(isolate, FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_string())
        );
        rt::object!(
            String16,
            payload = to_protocol_string(isolate, FunctionCallbackInfo::<Value>::index(info, 0).as_string())
        );
        {
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
                t.p(),
                BindingCallbackClosure { name, payload, context_id: &raw mut context_id },
            );
            V8InspectorImpl::for_each_session(inspector, context_group_id, t.live());
        }
    }
}

impl V8RuntimeAgentImpl {
    pub unsafe fn add_binding(this: *mut Self, context: *mut InspectedContext, name: *const String16) {
        let context_id = InspectedContext::context_id(context);
        let it = UnorderedMapI32UnorderedSet::find_mut(&raw mut (*this).m_active_bindings, name);
        if !eq(it, UnorderedMapI32UnorderedSet::end_mut(&raw mut (*this).m_active_bindings))
            && UnorderedSetI32EqualTo::count_2(&raw const (*it.arrow()).second, &raw const context_id) != 0
        {
            return;
        }
        let _handles = rt::scoped(HandleScope::new(V8InspectorImpl::isolate((*this).m_inspector)));
        let local_context = InspectedContext::context(context);
        let global = Context::global(Local::arrow(&raw const local_context));
        let v8_name = to_v8_string(V8InspectorImpl::isolate((*this).m_inspector), name);
        let mut function_value = Local::<Value>::new();
        rt::object!(microtasks = MicrotasksScope::construct(local_context, MicrotasksScopeType::DoNotRunMicrotasks));
        if MaybeLocal::to_local_2(
            &Function::make(
                local_context,
                Some(Self::binding_callback_c),
                Local::from_local(v8_name),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
            ),
            &raw mut function_value,
        ) {
            Object::set(Local::arrow(&raw const global), local_context, Local::from_local(v8_name), function_value);
            // The context might have been destroyed during the Set() call due to
            // re-entrant JS.
            if !rt::scoped(V8InspectorImpl::get_context_with_context_id(
                (*this).m_inspector,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
                context_id,
            ))
            .0
            .to_bool()
            {
                return;
            }
            UnorderedSetI32EqualTo::insert_copy_2(
                UnorderedMapI32UnorderedSet::index_copy_4(&raw mut (*this).m_active_bindings, name),
                &raw const context_id,
            );
        }
    }

    pub unsafe fn restore(this: *mut Self) {
        if {
            rt::temp!(t, String16);
            !DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), RUNTIME_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            )
        } {
            return;
        }
        Frontend::execution_contexts_cleared(&raw mut (*this).m_frontend);
        {
            rt::temp!(t, DispatchResponse);
            Self::enable(t.p(), this);
            t.live();
        }
        if {
            rt::temp!(t, String16);
            DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), CUSTOM_OBJECT_FORMATTER_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            )
        } {
            V8InspectorSessionImpl::set_custom_object_formatter_enabled((*this).m_session, true);
        }
        let mut size: i32 = 0;
        if {
            rt::temp!(t, String16);
            DictionaryValue::get_integer(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), MAX_CALL_STACK_SIZE_TO_CAPTURE.p() as *const i8);
                    t.live()
                },
                &raw mut size,
            )
        } {
            V8Debugger::set_max_call_stack_size_to_capture(V8InspectorImpl::debugger((*this).m_inspector), this, size);
        }
        {
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut InspectedContext)>>);
            V8InspectorImpl::for_each_context(
                (*this).m_inspector,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
                {
                    function::<__policy_func<unsafe fn(*const __policy_storage, *mut InspectedContext)>>::construct(
                        t.p(),
                        RestoreClosure { this_: this },
                    );
                    t.live()
                },
            );
        }
    }
}

impl V8RuntimeAgentImpl {
    /// Part of the protocol.
    pub unsafe fn enable(ret: *mut DispatchResponse, this: *mut Self) {
        if (*this).m_enabled {
            DispatchResponse::success(ret);
            return;
        }
        let object = V8InspectorImpl::client((*this).m_inspector);
        ((**(object as *const *const V8InspectorClientVtable)).begin_ensure_all_contexts_in_group)(
            object,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        );
        (*this).m_enabled = true;
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), RUNTIME_ENABLED.p() as *const i8);
                    t.live()
                },
                true,
            );
        }
        V8Debugger::set_max_call_stack_size_to_capture(
            V8InspectorImpl::debugger((*this).m_inspector),
            this,
            V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE,
        );
        V8InspectorSessionImpl::report_all_contexts((*this).m_session, this);
        let storage = V8InspectorImpl::ensure_console_message_storage(
            (*this).m_inspector,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        );
        // The message queue can be cleared by a getter during message formatting.
        // Make a copy of the message to avoid a UAF.
        // Also, the storage itself can be destroyed and recreated, so re-fetch the
        // storage on each iteration.
        let size = deque::size(V8ConsoleMessageStorage::messages(storage));
        let storage_id = V8ConsoleMessageStorage::id(storage);
        for i in 0..size {
            let inspector_storage = V8InspectorImpl::console_message_storage(
                (*this).m_inspector,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
            );
            if inspector_storage.is_null() || V8ConsoleMessageStorage::id(inspector_storage) != storage_id {
                break;
            }
            if i >= deque::size(V8ConsoleMessageStorage::messages(storage)) {
                break;
            }
            rt::object!(
                message = V8ConsoleMessage::construct_copy(
                    (*deque::index::<64>(V8ConsoleMessageStorage::messages(storage), i)).deref()
                )
            );
            if !Self::report_message(this, message, false) {
                break;
            }
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn disable(ret: *mut DispatchResponse, this: *mut Self) {
        if !(*this).m_enabled {
            DispatchResponse::success(ret);
            return;
        }
        (*this).m_enabled = false;
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), RUNTIME_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::remove((*this).m_state, {
                String16::construct_from_str(t.p(), CONTEXT_BINDINGS.p() as *const i8);
                t.live()
            });
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::remove((*this).m_state, {
                String16::construct_from_str(t.p(), GLOBAL_BINDINGS.p() as *const i8);
                t.live()
            });
        }
        V8Debugger::set_max_call_stack_size_to_capture(V8InspectorImpl::debugger((*this).m_inspector), this, -1);
        V8InspectorSessionImpl::set_custom_object_formatter_enabled((*this).m_session, false);
        Self::reset(this);
        let object = V8InspectorImpl::client((*this).m_inspector);
        ((**(object as *const *const V8InspectorClientVtable)).end_ensure_all_contexts_in_group)(
            object,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        );
        if !V8InspectorSessionImpl::debugger_agent((*this).m_session).is_null()
            && !V8DebuggerAgentImpl::enabled(V8InspectorSessionImpl::debugger_agent((*this).m_session))
        {
            {
                rt::temp!(t, DispatchResponse);
                V8DebuggerAgentImpl::set_async_call_stack_depth(
                    t.p(),
                    V8InspectorSessionImpl::debugger_agent((*this).m_session),
                    0,
                );
                t.live();
            }
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn reset(this: *mut Self) {
        UnorderedMapScript::clear(&raw mut (*this).m_compiled_scripts);
        if (*this).m_enabled {
            let mut session_id = V8InspectorSessionImpl::session_id((*this).m_session);
            {
                rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut InspectedContext)>>);
                V8InspectorImpl::for_each_context(
                    (*this).m_inspector,
                    V8InspectorSessionImpl::context_group_id((*this).m_session),
                    {
                        function::<__policy_func<unsafe fn(*const __policy_storage, *mut InspectedContext)>>::construct(
                            t.p(),
                            ResetClosure { session_id: &raw mut session_id },
                        );
                        t.live()
                    },
                );
            }
            Frontend::execution_contexts_cleared(&raw mut (*this).m_frontend);
        }
    }
}
