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
use crate::include::v8_context::Context;
use crate::include::v8_inspector::V8InspectorClientVtable;
use crate::src::inspector::v8_inspector_impl::V8InspectorImplVtable;

pub unsafe fn ensure_context(
    ret: Ptr<DispatchResponse>,
    inspector: Ptr<V8InspectorImpl>,
    context_group_id: i32,
    execution_context_id: optional_2<i32>,
    unique_context_id: Ptr<OptionalString16>,
    context_id: Ptr<i32>,
) {
    if execution_context_id.has_value() {
        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&unique_context_id.base) {
            DispatchResponse::invalid_params(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"contextId and uniqueContextId are mutually exclusive".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        *context_id.m() = *execution_context_id.value_mut();
    } else if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
        &unique_context_id.base,
    ) {
        rt::local!(unique_id = V8DebuggerId::construct_from_string16(unique_context_id.value_mut()));
        if !unique_id.is_valid() {
            DispatchResponse::invalid_params(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"invalid uniqueContextId".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        let id = inspector.resolve_unique_context_id(*unique_id);
        if id == 0 {
            DispatchResponse::invalid_params(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"uniqueContextId not found".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        *context_id.m() = id;
    } else {
        let _handles = rt::scoped(HandleScope::new(inspector.isolate()));
        let object = inspector.client();
        let default_context: Local<Context> = rt::same_bytes(((*object.cast::<Ptr<V8InspectorClientVtable>>())
            .ensure_default_context_in_group)(
            object.raw(), context_group_id
        ));
        if default_context.base.is_empty() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Cannot find default execution context".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        *context_id.m() = InspectedContext::context_id_with_context(default_context);
    }
    DispatchResponse::success(ret);
}

impl V8RuntimeAgentImpl {
    pub unsafe fn run_if_waiting_for_debugger(&self, ret: Ptr<DispatchResponse>) {
        if self.m_debugger_barrier.to_bool() {
            self.m_debugger_barrier.reset();
            DispatchResponse::success(ret);
            return;
        }
        // TODO(chromium:1352175): the below is provisional until client-side changes
        // land. The call should come through the barrier only once client properly
        // communicates whether the session is waiting for debugger.
        let object = self.m_inspector.client();
        ((*object.cast::<Ptr<V8InspectorClientVtable>>()).run_if_waiting_for_debugger)(
            object.raw(),
            self.m_session.context_group_id(),
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_isolate_id(&self, ret: Ptr<DispatchResponse>, out_isolate_id: Ptr<String16>) {
        if !matches!(self.m_session.client_trust_level(), ClientTrustLevel::FullyTrusted) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Runtime.getIsolateId is not allowed for untrusted clients".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        rt::local!(buf, [i8; 40]);
        rt::snprintf(
            buf.cast::<i8>(),
            rt::len(buf),
            c"%lx".p(),
            rt::va!(((*self.m_inspector.cast::<Ptr<V8InspectorImplVtable>>()).isolate_id)(self.m_inspector.raw())),
        );
        {
            rt::object!(t = String16::construct_from_str(buf.cast()));
            out_isolate_id.assign_move(t);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn terminate_execution(
        &self,
        mut callback: unique_ptr<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>,
    ) {
        let _callback = rt::guard(callback.p());
        if !matches!(self.m_session.client_trust_level(), ClientTrustLevel::FullyTrusted) {
            {
                let a = callback.arrow();
                rt::scoped!(
                    string,
                    t = string::with_value(
                        c"Runtime.terminateExecution is not allowed for untrusted clients".p(),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                rt::object!(t_2 = DispatchResponse::server_error(t.p()));
                a.cast::<TerminateExecutionCallbackImpl>().send_failure(t_2);
            }
            return;
        }
        let _handles = rt::scoped(HandleScope::new(self.m_inspector.isolate()));
        let object = self.m_inspector.client();
        let default_context: Local<Context> = rt::same_bytes(((*object.cast::<Ptr<V8InspectorClientVtable>>())
            .ensure_default_context_in_group)(
            object.raw(), self.m_session.context_group_id()
        ));
        self.m_inspector.debugger().terminate_execution(default_context, unique_ptr::new_move(callback.p()));
    }
}

impl V8RuntimeAgentImpl {
    pub unsafe extern "C" fn binding_callback_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::binding_callback(Ptr::new(p0))
    }

    pub unsafe fn add_binding(&self, context: Ptr<InspectedContext>, name: Ptr<String16>) {
        let context_id = context.context_id();
        let it = self.m_active_bindings.find_mut(name);
        if !eq(it, self.m_active_bindings.end_mut()) && it.second.count(context_id.p()) != 0 {
            return;
        }
        let _handles = rt::scoped(HandleScope::new(self.m_inspector.isolate()));
        let local_context = context.context();
        let global = local_context.global();
        let v8_name = to_v8_string(self.m_inspector.isolate(), name);
        let mut function_value = Local::<Value>::new();
        rt::object!(microtasks = MicrotasksScope::construct(local_context, MicrotasksScopeType::DoNotRunMicrotasks));
        if Function::make(
            local_context,
            Some(Self::binding_callback_c),
            Local::from_local(v8_name),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        )
        .to_local_2(function_value.p())
        {
            global.set(local_context, Local::from_local(v8_name), function_value);
            // The context might have been destroyed during the Set() call due to
            // re-entrant JS.
            if !rt::scoped(self.m_inspector.get_context_with_context_id(self.m_session.context_group_id(), context_id))
                .0
                .to_bool()
            {
                return;
            }
            self.m_active_bindings.index_copy(name).insert_copy(context_id.p());
        }
    }

    /// Part of the protocol.
    pub unsafe fn enable(&self, ret: Ptr<DispatchResponse>) {
        if self.m_enabled {
            DispatchResponse::success(ret);
            return;
        }
        let object = self.m_inspector.client();
        ((*object.cast::<Ptr<V8InspectorClientVtable>>()).begin_ensure_all_contexts_in_group)(
            object.raw(),
            self.m_session.context_group_id(),
        );
        self.m().m_enabled = true;
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(RUNTIME_ENABLED.p().cast());
                    t.live()
                },
                true,
            );
        }
        self.m_inspector
            .debugger()
            .set_max_call_stack_size_to_capture(self.p(), V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE);
        self.m_session.report_all_contexts(self.p());
        let storage = self.m_inspector.ensure_console_message_storage(self.m_session.context_group_id());
        // The message queue can be cleared by a getter during message formatting.
        // Make a copy of the message to avoid a UAF.
        // Also, the storage itself can be destroyed and recreated, so re-fetch the
        // storage on each iteration.
        let size = storage.messages().size();
        let storage_id = storage.id();
        for i in 0..size {
            let inspector_storage = self.m_inspector.console_message_storage(self.m_session.context_group_id());
            if inspector_storage.is_null() || inspector_storage.id() != storage_id {
                break;
            }
            if i >= storage.messages().size() {
                break;
            }
            rt::object!(message = V8ConsoleMessage::construct_copy((*storage.messages().index::<64>(i)).deref()));
            if !self.report_message(message, false) {
                break;
            }
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn disable(&self, ret: Ptr<DispatchResponse>) {
        if !self.m_enabled {
            DispatchResponse::success(ret);
            return;
        }
        self.m().m_enabled = false;
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(RUNTIME_ENABLED.p().cast());
                    t.live()
                },
                false,
            );
        }
        {
            rt::temp!(t, String16);
            self.m_state.remove({
                t.p().construct_from_str(CONTEXT_BINDINGS.p().cast());
                t.live()
            });
        }
        {
            rt::temp!(t, String16);
            self.m_state.remove({
                t.p().construct_from_str(GLOBAL_BINDINGS.p().cast());
                t.live()
            });
        }
        self.m_inspector.debugger().set_max_call_stack_size_to_capture(self.p(), -1);
        self.m_session.set_custom_object_formatter_enabled(false);
        self.reset();
        let object = self.m_inspector.client();
        ((*object.cast::<Ptr<V8InspectorClientVtable>>()).end_ensure_all_contexts_in_group)(
            object.raw(),
            self.m_session.context_group_id(),
        );
        if !self.m_session.debugger_agent().is_null() && !self.m_session.debugger_agent().enabled() {
            rt::temp!(t, DispatchResponse);
            self.m_session.debugger_agent().set_async_call_stack_depth(t.p(), 0);
            t.live();
        }
        DispatchResponse::success(ret);
    }
}
