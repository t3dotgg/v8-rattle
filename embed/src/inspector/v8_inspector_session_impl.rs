// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-inspector-session-impl.cc, src/inspector/v8-inspector-session-impl.h
// What libv8.so has in another form than src/inspector/v8_inspector_session_impl.rs, or alone.

use super::*;
use crate::include::v8_inspector::ManagedChannelVtable;
use crate::src::inspector::v8_inspector_impl::V8InspectorImplVtable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionImplVtable {
    pub destroy: unsafe extern "C" fn(*mut V8InspectorSessionImpl),
    pub delete: unsafe extern "C" fn(*mut V8InspectorSessionImpl),
    pub add_inspected_object: unsafe extern "C" fn(*mut V8InspectorSessionImpl, usize),
    pub dispatch_protocol_message: unsafe extern "C" fn(*mut V8InspectorSessionImpl, StringView, StringView),
    pub state: unsafe extern "C" fn(*mut vector<u8, allocator<u8>>, *mut V8InspectorSessionImpl),
    pub supported_domains: unsafe extern "C" fn(*mut VectorDomain, *mut V8InspectorSessionImpl),
    pub schedule_pause_on_next_statement: unsafe extern "C" fn(*mut V8InspectorSessionImpl, StringView, StringView),
    pub cancel_pause_on_next_statement: unsafe extern "C" fn(*mut V8InspectorSessionImpl),
    pub break_program: unsafe extern "C" fn(*mut V8InspectorSessionImpl, StringView, StringView),
    pub set_skip_all_pauses: unsafe extern "C" fn(*mut V8InspectorSessionImpl, bool),
    pub set_skip_all_pauses_for_internal_use: unsafe extern "C" fn(*mut V8InspectorSessionImpl, bool),
    pub resume: unsafe extern "C" fn(*mut V8InspectorSessionImpl, bool),
    pub step_over: unsafe extern "C" fn(*mut V8InspectorSessionImpl),
    pub search_in_text_by_lines:
        unsafe extern "C" fn(*mut VectorSearchMatch, *mut V8InspectorSessionImpl, StringView, StringView, bool, bool),
    pub wrap_object: unsafe extern "C" fn(*mut V8InspectorSessionImpl, usize, usize, StringView, bool) -> usize,
    pub unwrap_object: unsafe extern "C" fn(
        *mut V8InspectorSessionImpl,
        *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
        StringView,
        *mut Local<Value>,
        *mut Local<Context>,
        *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) -> bool,
    pub release_object_group: unsafe extern "C" fn(*mut V8InspectorSessionImpl, StringView),
    pub trigger_precise_coverage_delta_update: unsafe extern "C" fn(*mut V8InspectorSessionImpl, StringView),
    pub evaluate: unsafe extern "C" fn(*mut V8InspectorSessionImpl, usize, StringView, bool) -> EvaluateResult,
    pub stop: unsafe extern "C" fn(*mut V8InspectorSessionImpl),
    pub send_protocol_response: unsafe fn(*mut V8InspectorSessionImpl, i32, usize),
    pub send_protocol_notification: unsafe fn(*mut V8InspectorSessionImpl, usize),
    pub flush_protocol_notifications: unsafe fn(*mut V8InspectorSessionImpl),
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_destroy(p0: *mut V8InspectorSessionImpl) {
    V8InspectorSessionImpl::destroy(p0)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_delete(p0: *mut V8InspectorSessionImpl) {
    V8InspectorSessionImpl::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_add_inspected_object(p0: *mut V8InspectorSessionImpl, p1: usize) {
    V8InspectorSessionImpl::add_inspected_object(p0, rt::same_bytes(p1))
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_dispatch_protocol_message(
    p0: *mut V8InspectorSessionImpl,
    p1: StringView,
    p2: StringView,
) {
    V8InspectorSessionImpl::dispatch_protocol_message(p0, p1, p2)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_state(
    p0: *mut vector<u8, allocator<u8>>,
    p1: *mut V8InspectorSessionImpl,
) {
    V8InspectorSessionImpl::state(p0, p1)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_supported_domains(
    p0: *mut VectorDomain,
    p1: *mut V8InspectorSessionImpl,
) {
    V8InspectorSessionImpl::supported_domains(p0, p1)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_schedule_pause_on_next_statement(
    p0: *mut V8InspectorSessionImpl,
    p1: StringView,
    p2: StringView,
) {
    V8InspectorSessionImpl::schedule_pause_on_next_statement(p0, p1, p2)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_cancel_pause_on_next_statement(p0: *mut V8InspectorSessionImpl) {
    V8InspectorSessionImpl::cancel_pause_on_next_statement(p0)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_break_program(
    p0: *mut V8InspectorSessionImpl,
    p1: StringView,
    p2: StringView,
) {
    V8InspectorSessionImpl::break_program(p0, p1, p2)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_set_skip_all_pauses(p0: *mut V8InspectorSessionImpl, p1: bool) {
    V8InspectorSessionImpl::set_skip_all_pauses(p0, p1)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_set_skip_all_pauses_for_internal_use(
    p0: *mut V8InspectorSessionImpl,
    p1: bool,
) {
    V8InspectorSessionImpl::set_skip_all_pauses_for_internal_use(p0, p1)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_resume(p0: *mut V8InspectorSessionImpl, p1: bool) {
    V8InspectorSessionImpl::resume(p0, p1)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_step_over(p0: *mut V8InspectorSessionImpl) {
    V8InspectorSessionImpl::step_over(p0)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_search_in_text_by_lines(
    p0: *mut VectorSearchMatch,
    p1: *mut V8InspectorSessionImpl,
    p2: StringView,
    p3: StringView,
    p4: bool,
    p5: bool,
) {
    V8InspectorSessionImpl::search_in_text_by_lines(p0, p1, p2, p3, p4, p5)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_wrap_object(
    p0: *mut V8InspectorSessionImpl,
    p1: usize,
    p2: usize,
    p3: StringView,
    p4: bool,
) -> usize {
    rt::same_bytes(V8InspectorSessionImpl::wrap_object(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4))
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_unwrap_object(
    p0: *mut V8InspectorSessionImpl,
    p1: *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    p2: StringView,
    p3: *mut Local<Value>,
    p4: *mut Local<Context>,
    p5: *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
) -> bool {
    V8InspectorSessionImpl::unwrap_object_string_buffer(p0, p1, p2, p3, p4, p5)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_release_object_group(
    p0: *mut V8InspectorSessionImpl,
    p1: StringView,
) {
    V8InspectorSessionImpl::release_object_group(p0, p1)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_trigger_precise_coverage_delta_update(
    p0: *mut V8InspectorSessionImpl,
    p1: StringView,
) {
    V8InspectorSessionImpl::trigger_precise_coverage_delta_update(p0, p1)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_evaluate(
    p0: *mut V8InspectorSessionImpl,
    p1: usize,
    p2: StringView,
    p3: bool,
) -> EvaluateResult {
    V8InspectorSessionImpl::evaluate(p0, rt::same_bytes(p1), p2, p3)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_stop(p0: *mut V8InspectorSessionImpl) {
    V8InspectorSessionImpl::stop(p0)
}

pub static V8_INSPECTOR_SESSION_IMPL_VTABLE: rt::Const<(
    rt::VTable<V8InspectorSessionImplVtable>,
    rt::VTable<FrontendChannelVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorSessionImplVtable {
            destroy: v8_inspector_session_impl_vtable_destroy,
            delete: v8_inspector_session_impl_vtable_delete,
            add_inspected_object: v8_inspector_session_impl_vtable_add_inspected_object,
            dispatch_protocol_message: v8_inspector_session_impl_vtable_dispatch_protocol_message,
            state: v8_inspector_session_impl_vtable_state,
            supported_domains: v8_inspector_session_impl_vtable_supported_domains,
            schedule_pause_on_next_statement: v8_inspector_session_impl_vtable_schedule_pause_on_next_statement,
            cancel_pause_on_next_statement: v8_inspector_session_impl_vtable_cancel_pause_on_next_statement,
            break_program: v8_inspector_session_impl_vtable_break_program,
            set_skip_all_pauses: v8_inspector_session_impl_vtable_set_skip_all_pauses,
            set_skip_all_pauses_for_internal_use: v8_inspector_session_impl_vtable_set_skip_all_pauses_for_internal_use,
            resume: v8_inspector_session_impl_vtable_resume,
            step_over: v8_inspector_session_impl_vtable_step_over,
            search_in_text_by_lines: v8_inspector_session_impl_vtable_search_in_text_by_lines,
            wrap_object: v8_inspector_session_impl_vtable_wrap_object,
            unwrap_object: v8_inspector_session_impl_vtable_unwrap_object,
            release_object_group: v8_inspector_session_impl_vtable_release_object_group,
            trigger_precise_coverage_delta_update:
                v8_inspector_session_impl_vtable_trigger_precise_coverage_delta_update,
            evaluate: v8_inspector_session_impl_vtable_evaluate,
            stop: v8_inspector_session_impl_vtable_stop,
            send_protocol_response: |p0, p1, p2| unsafe {
                V8InspectorSessionImpl::send_protocol_response(p0, p1, rt::same_bytes(p2))
            },
            send_protocol_notification: |p0, p1| unsafe {
                V8InspectorSessionImpl::send_protocol_notification(p0, rt::same_bytes(p1))
            },
            flush_protocol_notifications: V8InspectorSessionImpl::flush_protocol_notifications,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(V8InspectorSessionImpl, base_frontend_channel) as isize),
        type_info: std::ptr::null(),
        slots: FrontendChannelVtable {
            destroy: |p0| unsafe {
                V8InspectorSessionImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                        as *mut V8InspectorSessionImpl,
                )
            },
            delete: |p0| unsafe {
                V8InspectorSessionImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                        as *mut V8InspectorSessionImpl,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel)) as *mut rt::c_void
                );
            },
            send_protocol_response: |p0, p1, p2| unsafe {
                V8InspectorSessionImpl::send_protocol_response(
                    (p0 as *mut u8).sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                        as *mut V8InspectorSessionImpl,
                    p1,
                    rt::same_bytes(p2),
                )
            },
            send_protocol_notification: |p0, p1| unsafe {
                V8InspectorSessionImpl::send_protocol_notification(
                    (p0 as *mut u8).sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                        as *mut V8InspectorSessionImpl,
                    rt::same_bytes(p1),
                )
            },
            flush_protocol_notifications: |p0| unsafe {
                V8InspectorSessionImpl::flush_protocol_notifications(
                    (p0 as *mut u8).sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                        as *mut V8InspectorSessionImpl,
                )
            },
        },
    },
));

pub unsafe fn v8_inspector_session_can_dispatch_method_for_cxx(
    _0: usize,
    _1: usize,
    _2: usize,
    _3: usize,
    _4: usize,
    _5: usize,
    s0: usize,
    s1: usize,
    s2: usize,
) -> usize {
    let r = V8InspectorSession::can_dispatch_method(rt::from_c_words::<StringView, 3>([s0, s1, s2]));
    r as usize
}

pub unsafe fn v8_context_info_execution_context_id_for_cxx(i0: usize) -> usize {
    let r = V8ContextInfo::execution_context_id(rt::from_c_words::<Local<Context>, 1>([i0]));
    r as usize
}

impl V8InspectorSessionImpl {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_v8_inspector_session.vptr = rt::table!(V8_INSPECTOR_SESSION_IMPL_VTABLE);
        (*this).base_frontend_channel.vptr = rt::table!(V8_INSPECTOR_SESSION_IMPL_VTABLE, 1);
        {
            let _scope = rt::scoped(IsolateScope::new(V8InspectorImpl::isolate((*this).m_inspector)));
            Self::discard_injected_scripts(this);
            {
                rt::temp!(t, DispatchResponse);
                V8ConsoleAgentImpl::disable(t.p(), (*this).m_console_agent.arrow());
                t.live();
            }
            if (*this).m_profiler_agent.to_bool() {
                {
                    rt::temp!(t, DispatchResponse);
                    V8ProfilerAgentImpl::disable(t.p(), (*this).m_profiler_agent.arrow());
                    t.live();
                }
            }
            if (*this).m_heap_profiler_agent.to_bool() {
                {
                    rt::temp!(t, DispatchResponse);
                    V8HeapProfilerAgentImpl::disable(t.p(), (*this).m_heap_profiler_agent.arrow());
                    t.live();
                }
            }
            {
                rt::temp!(t, DispatchResponse);
                V8DebuggerAgentImpl::disable(t.p(), (*this).m_debugger_agent.arrow());
                t.live();
            }
            {
                rt::temp!(t, DispatchResponse);
                V8RuntimeAgentImpl::disable(t.p(), (*this).m_runtime_agent.arrow());
                t.live();
            }
            V8InspectorImpl::disconnect((*this).m_inspector, this);
        }
        weak_ptr::<Self>::destroy(&raw mut (*this).m_weak_this);
        VectorV8InspectorSessionInspectable::destroy_v8_inspector_session_inspectable(
            &raw mut (*this).m_inspected_objects,
        );
        unique_ptr::<V8SchemaAgentImpl, default_delete<V8SchemaAgentImpl>>::destroy::<(), (), ()>(
            &raw mut (*this).m_schema_agent,
        );
        unique_ptr::<V8ConsoleAgentImpl, default_delete<V8ConsoleAgentImpl>>::destroy::<(), (), ()>(
            &raw mut (*this).m_console_agent,
        );
        unique_ptr::<V8ProfilerAgentImpl, default_delete<V8ProfilerAgentImpl>>::destroy::<(), (), ()>(
            &raw mut (*this).m_profiler_agent,
        );
        unique_ptr::<V8HeapProfilerAgentImpl, default_delete<V8HeapProfilerAgentImpl>>::destroy::<(), (), ()>(
            &raw mut (*this).m_heap_profiler_agent,
        );
        unique_ptr::<V8DebuggerAgentImpl, default_delete<V8DebuggerAgentImpl>>::destroy::<(), (), ()>(
            &raw mut (*this).m_debugger_agent,
        );
        unique_ptr::<V8RuntimeAgentImpl, default_delete<V8RuntimeAgentImpl>>::destroy::<(), (), ()>(
            &raw mut (*this).m_runtime_agent,
        );
        unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::destroy::<(), (), ()>(&raw mut (*this).m_state);
        UberDispatcher::destroy(&raw mut (*this).m_dispatcher);
        BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::destroy(&raw mut (*this).m_channel);
        FrontendChannel::destroy(rt::base_after::<V8InspectorSession, _, _>(this));
        V8InspectorSession::destroy(this as *mut V8InspectorSession);
    }

    /// protocol::FrontendChannel implementation.
    pub unsafe fn send_protocol_response(
        this: *mut Self,
        call_id: i32,
        mut message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _message = rt::guard(&raw mut message);
        let object = BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(&raw const (*this).m_channel);
        ((**(object as *const *const ManagedChannelVtable)).send_response)(
            object,
            call_id,
            rt::same_bytes(Self::serialize_for_frontend(
                this,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut message),
            )),
        );
    }

    pub unsafe fn send_protocol_notification(
        this: *mut Self,
        mut message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _message = rt::guard(&raw mut message);
        let object = BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(&raw const (*this).m_channel);
        ((**(object as *const *const ManagedChannelVtable)).send_notification)(
            object,
            rt::same_bytes(Self::serialize_for_frontend(
                this,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut message),
            )),
        );
    }

    pub unsafe fn flush_protocol_notifications(this: *mut Self) {
        let object = BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(&raw const (*this).m_channel);
        ((**(object as *const *const ManagedChannelVtable)).flush_protocol_notifications)(object);
    }

    pub unsafe fn discard_injected_scripts(this: *mut Self) {
        VectorV8InspectorSessionInspectable::clear_v8_inspector_session_inspectable(
            &raw mut (*this).m_inspected_objects,
        );
        let mut session_id = (*this).m_session_id;
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectedContext>);
            V8InspectorImpl::for_each_context((*this).m_inspector, (*this).m_context_group_id, {
                function::<*const __policy_storage, *mut InspectedContext>::construct::<DiscardInjectedScriptsClosure>(
                    t.p(),
                    DiscardInjectedScriptsClosure { session_id: &raw mut session_id },
                );
                t.live()
            });
        }
        PromiseHandlerTracker::make_weak_for_session(
            V8InspectorImpl::promise_handler_tracker((*this).m_inspector),
            session_id,
        );
    }
}

impl V8InspectorSessionImpl {
    pub unsafe fn isolate_id(this: *const Self) -> usize {
        if matches!((*this).m_client_trust_level, ClientTrustLevel::FullyTrusted) {
            ((**((*this).m_inspector as *const *const V8InspectorImplVtable)).isolate_id)((*this).m_inspector)
        } else {
            0
        }
    }
}

impl V8InspectorSessionImpl {
    pub unsafe fn unwrap_object_string_buffer(
        this: *mut Self,
        error: *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
        object_id: StringView,
        object: *mut Local<Value>,
        context: *mut Local<Context>,
        object_group: *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) -> bool {
        rt::scoped!(String16, object_group_string = String16::new());
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, String16);
            to_string16(t.p(), &raw const object_id);
            Self::unwrap_object(
                response,
                this,
                t.live(),
                object,
                context,
                if !object_group.is_null() { &raw mut object_group_string } else { std::ptr::null_mut::<String16>() },
            );
        }
        let _response = rt::guard(response);
        if DispatchResponse::is_error(response) {
            if !error.is_null() {
                let msg = DispatchResponse::message(response);
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, unique_ptr<StringBuffer, default_delete<StringBuffer>>);
                    String16::from_utf8(t.p(), string::data(msg), string::size(msg));
                    *t_2.p() = string_buffer_from(t.live());
                    unique_ptr::<StringBuffer, default_delete<StringBuffer>>::assign_move_string_buffer(
                        error,
                        t_2.live(),
                    );
                }
            }
            return false;
        }
        if !object_group.is_null() {
            unique_ptr::<StringBuffer, default_delete<StringBuffer>>::assign_move_string_buffer(
                object_group,
                &mut rt::scoped(string_buffer_from(
                    &mut rt::scoped(String16::new_move(&raw mut object_group_string)).0,
                ))
                .0,
            );
        }
        true
    }
}

impl V8InspectorSessionImpl {
    /// V8InspectorSession implementation.
    pub unsafe fn dispatch_protocol_message(this: *mut Self, message: StringView, associated_data: StringView) {
        rt::object!(
            allow_script = AllowJavascriptExecutionScope::construct(V8InspectorImpl::isolate((*this).m_inspector))
        );
        let _keep_alive = rt::scoped(KeepSessionAliveScope::new(this));
        rt::scoped!(vector<u8, allocator<u8>>, converted_cbor = vector::<u8, allocator<u8>>::new());
        let cbor: span<u8, *const u8> = if is_cbor_message(message) {
            (*this).use_binary_protocol = true;
            {
                rt::temp!(t, String16);
                DictionaryValue::set_boolean(
                    (*this).m_state.arrow(),
                    {
                        String16::construct_from_str(t.p(), c"use_binary_protocol".as_ptr());
                        t.live()
                    },
                    true,
                );
            }
            span::<u8, *const u8>::with_first(
                StringView::characters8(&raw const message),
                StringView::length(&raw const message),
            )
        } else {
            // We're ignoring the return value of the conversion function
            // intentionally. It means the |parsed_message| below will be nullptr.
            let status = convert_to_cbor(message, &raw mut converted_cbor);
            if !status.ok() {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, DispatchResponse);
                    let object =
                        BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(&raw const (*this).m_channel);
                    ((**(object as *const *const ManagedChannelVtable)).send_notification)(
                        object,
                        rt::same_bytes(Self::serialize_for_frontend(
                            this,
                            create_error_notification({
                                DispatchResponse::parse_error(t_2.p(), {
                                    Status::to_ascii_string(t.p(), &raw const status);
                                    t.live()
                                });
                                t_2.live()
                            }),
                        )),
                    );
                }
                return;
            }
            span_from_vector::<u8>(&raw const converted_cbor)
        };
        rt::scoped!(string, associated_data_copy = string::new());
        let associated_data_view: string_view = if StringView::is8_bit(&raw const associated_data) {
            string_view::with_s(
                StringView::characters8(&raw const associated_data) as *const i8,
                StringView::length(&raw const associated_data),
            )
        } else {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, string);
                String16::utf8(t_2.p(), {
                    to_string16(t.p(), &raw const associated_data);
                    t.live()
                });
                string::assign_move(&raw mut associated_data_copy, t_2.live());
            }
            string::to_string_view(&raw const associated_data_copy)
        };
        rt::object!(
            dispatchable = Dispatchable::construct(cbor, associated_data_view, &mut rt::scoped(function_28::new()).0)
        );
        if !Dispatchable::ok(dispatchable) {
            if !Dispatchable::has_call_id(dispatchable) {
                {
                    rt::temp!(t, DispatchResponse);
                    let object =
                        BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(&raw const (*this).m_channel);
                    ((**(object as *const *const ManagedChannelVtable)).send_notification)(
                        object,
                        rt::same_bytes(Self::serialize_for_frontend(
                            this,
                            create_error_notification({
                                Dispatchable::dispatch_error(t.p(), dispatchable);
                                t.live()
                            }),
                        )),
                    );
                }
            } else {
                {
                    rt::temp!(t, DispatchResponse);
                    let object =
                        BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(&raw const (*this).m_channel);
                    ((**(object as *const *const ManagedChannelVtable)).send_response)(
                        object,
                        Dispatchable::call_id(dispatchable),
                        rt::same_bytes(Self::serialize_for_frontend(
                            this,
                            create_error_response(Dispatchable::call_id(dispatchable), {
                                Dispatchable::dispatch_error(t.p(), dispatchable);
                                t.live()
                            }),
                        )),
                    );
                }
            }
            return;
        }
        UberDispatcher::dispatch(&raw mut (*this).m_dispatcher, dispatchable);
    }
}
