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
    pub add_inspected_object: unsafe extern "C" fn(*mut V8InspectorSessionImpl, u64),
    pub dispatch_protocol_message:
        unsafe extern "C" fn(*mut V8InspectorSessionImpl, rt::InMemory<[u64; 3]>, rt::InMemory<[u64; 3]>),
    pub state: unsafe extern "C" fn(*mut vector<u8, allocator<u8>>, *mut V8InspectorSessionImpl),
    pub supported_domains: unsafe extern "C" fn(*mut VectorDomain, *mut V8InspectorSessionImpl),
    pub schedule_pause_on_next_statement:
        unsafe extern "C" fn(*mut V8InspectorSessionImpl, rt::InMemory<[u64; 3]>, rt::InMemory<[u64; 3]>),
    pub cancel_pause_on_next_statement: unsafe extern "C" fn(*mut V8InspectorSessionImpl),
    pub break_program:
        unsafe extern "C" fn(*mut V8InspectorSessionImpl, rt::InMemory<[u64; 3]>, rt::InMemory<[u64; 3]>),
    pub set_skip_all_pauses: unsafe extern "C" fn(*mut V8InspectorSessionImpl, bool),
    pub set_skip_all_pauses_for_internal_use: unsafe extern "C" fn(*mut V8InspectorSessionImpl, bool),
    pub resume: unsafe extern "C" fn(*mut V8InspectorSessionImpl, bool),
    pub step_over: unsafe extern "C" fn(*mut V8InspectorSessionImpl),
    pub search_in_text_by_lines: unsafe extern "C" fn(
        *mut VectorSearchMatch,
        *mut V8InspectorSessionImpl,
        rt::InMemory<[u64; 3]>,
        rt::InMemory<[u64; 3]>,
        bool,
        bool,
    ),
    pub wrap_object: unsafe extern "C" fn(*mut V8InspectorSessionImpl, u64, u64, rt::InMemory<[u64; 3]>, bool) -> u64,
    pub unwrap_object: unsafe extern "C" fn(
        *mut V8InspectorSessionImpl,
        *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
        rt::InMemory<[u64; 3]>,
        *mut Local<Value>,
        *mut Local<Context>,
        *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) -> bool,
    pub release_object_group: unsafe extern "C" fn(*mut V8InspectorSessionImpl, rt::InMemory<[u64; 3]>),
    pub trigger_precise_coverage_delta_update:
        unsafe extern "C" fn(*mut V8InspectorSessionImpl, rt::InMemory<[u64; 3]>),
    pub evaluate:
        unsafe extern "C" fn(*mut V8InspectorSessionImpl, u64, rt::InMemory<[u64; 3]>, bool) -> rt::Words<u64, u64>,
    pub stop: unsafe extern "C" fn(*mut V8InspectorSessionImpl),
    pub send_protocol_response: unsafe fn(*mut V8InspectorSessionImpl, i32, usize),
    pub send_protocol_notification: unsafe fn(*mut V8InspectorSessionImpl, usize),
    pub flush_protocol_notifications: unsafe fn(*mut V8InspectorSessionImpl),
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_destroy(p0: *mut V8InspectorSessionImpl) { (*p0).destroy() }

unsafe extern "C" fn v8_inspector_session_impl_vtable_delete(p0: *mut V8InspectorSessionImpl) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_add_inspected_object(p0: *mut V8InspectorSessionImpl, p1: u64) {
    (*p0).add_inspected_object(rt::same_bytes(p1))
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_dispatch_protocol_message(
    p0: *mut V8InspectorSessionImpl,
    p1: rt::InMemory<[u64; 3]>,
    p2: rt::InMemory<[u64; 3]>,
) {
    (*p0).dispatch_protocol_message(rt::same_bytes(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_state(
    p0: *mut vector<u8, allocator<u8>>,
    p1: *mut V8InspectorSessionImpl,
) {
    (*p1).state(Ptr::new(p0))
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_supported_domains(
    p0: *mut VectorDomain,
    p1: *mut V8InspectorSessionImpl,
) {
    (*p1).supported_domains(Ptr::new(p0))
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_schedule_pause_on_next_statement(
    p0: *mut V8InspectorSessionImpl,
    p1: rt::InMemory<[u64; 3]>,
    p2: rt::InMemory<[u64; 3]>,
) {
    (*p0).schedule_pause_on_next_statement(rt::same_bytes(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_cancel_pause_on_next_statement(p0: *mut V8InspectorSessionImpl) {
    (*p0).cancel_pause_on_next_statement()
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_break_program(
    p0: *mut V8InspectorSessionImpl,
    p1: rt::InMemory<[u64; 3]>,
    p2: rt::InMemory<[u64; 3]>,
) {
    (*p0).break_program(rt::same_bytes(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_set_skip_all_pauses(p0: *mut V8InspectorSessionImpl, p1: bool) {
    (*p0).set_skip_all_pauses(p1)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_set_skip_all_pauses_for_internal_use(
    p0: *mut V8InspectorSessionImpl,
    p1: bool,
) {
    (*p0).set_skip_all_pauses_for_internal_use(p1)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_resume(p0: *mut V8InspectorSessionImpl, p1: bool) {
    (*p0).resume(p1)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_step_over(p0: *mut V8InspectorSessionImpl) { (*p0).step_over() }

unsafe extern "C" fn v8_inspector_session_impl_vtable_search_in_text_by_lines(
    p0: *mut VectorSearchMatch,
    p1: *mut V8InspectorSessionImpl,
    p2: rt::InMemory<[u64; 3]>,
    p3: rt::InMemory<[u64; 3]>,
    p4: bool,
    p5: bool,
) {
    (*p1).search_in_text_by_lines(Ptr::new(p0), rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_wrap_object(
    p0: *mut V8InspectorSessionImpl,
    p1: u64,
    p2: u64,
    p3: rt::InMemory<[u64; 3]>,
    p4: bool,
) -> u64 {
    rt::same_bytes((*p0).wrap_object(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4))
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_unwrap_object(
    p0: *mut V8InspectorSessionImpl,
    p1: *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    p2: rt::InMemory<[u64; 3]>,
    p3: *mut Local<Value>,
    p4: *mut Local<Context>,
    p5: *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
) -> bool {
    (*p0).unwrap_object_string_buffer(Ptr::new(p1), rt::same_bytes(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5))
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_release_object_group(
    p0: *mut V8InspectorSessionImpl,
    p1: rt::InMemory<[u64; 3]>,
) {
    (*p0).release_object_group(rt::same_bytes(p1))
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_trigger_precise_coverage_delta_update(
    p0: *mut V8InspectorSessionImpl,
    p1: rt::InMemory<[u64; 3]>,
) {
    (*p0).trigger_precise_coverage_delta_update(rt::same_bytes(p1))
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_evaluate(
    p0: *mut V8InspectorSessionImpl,
    p1: u64,
    p2: rt::InMemory<[u64; 3]>,
    p3: bool,
) -> rt::Words<u64, u64> {
    rt::same_bytes((*p0).evaluate(rt::same_bytes(p1), rt::same_bytes(p2), p3))
}

unsafe extern "C" fn v8_inspector_session_impl_vtable_stop(p0: *mut V8InspectorSessionImpl) { (*p0).stop() }

pub static V8_INSPECTOR_SESSION_IMPL_VTABLE: rt::Const<(
    rt::VTable<V8InspectorSessionImplVtable>,
    rt::VTable<FrontendChannelVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            send_protocol_response: |p0, p1, p2| unsafe { (*p0).send_protocol_response(p1, rt::same_bytes(p2)) },
            send_protocol_notification: |p0, p1| unsafe { (*p0).send_protocol_notification(rt::same_bytes(p1)) },
            flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(V8InspectorSessionImpl, base_frontend_channel) as isize),
        type_info: ptr::null(),
        slots: FrontendChannelVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                    .cast::<V8InspectorSessionImpl>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                    .cast::<V8InspectorSessionImpl>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                        .cast::<rt::c_void>(),
                );
            },
            send_protocol_response: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                    .cast::<V8InspectorSessionImpl>()
                    .send_protocol_response(p1, rt::same_bytes(p2))
            },
            send_protocol_notification: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                    .cast::<V8InspectorSessionImpl>()
                    .send_protocol_notification(rt::same_bytes(p1))
            },
            flush_protocol_notifications: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                    .cast::<V8InspectorSessionImpl>()
                    .flush_protocol_notifications()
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
    /// protocol::FrontendChannel implementation.
    pub unsafe fn send_protocol_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _message = rt::guard(message.p());
        let object = self.m_channel.arrow();
        ((*object.cast::<Ptr<ManagedChannelVtable>>()).send_response)(
            object.raw(),
            call_id,
            rt::same_bytes(self.serialize_for_frontend(unique_ptr::new_move(message.p()))),
        );
    }

    pub unsafe fn send_protocol_notification(
        &self,
        mut message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _message = rt::guard(message.p());
        let object = self.m_channel.arrow();
        ((*object.cast::<Ptr<ManagedChannelVtable>>()).send_notification)(
            object.raw(),
            rt::same_bytes(self.serialize_for_frontend(unique_ptr::new_move(message.p()))),
        );
    }

    pub unsafe fn flush_protocol_notifications(&self) {
        let object = self.m_channel.arrow();
        ((*object.cast::<Ptr<ManagedChannelVtable>>()).flush_protocol_notifications)(object.raw());
    }

    pub unsafe fn isolate_id(&self) -> usize {
        if matches!(self.m_client_trust_level, ClientTrustLevel::FullyTrusted) {
            ((*self.m_inspector.cast::<Ptr<V8InspectorImplVtable>>()).isolate_id)(self.m_inspector.raw())
        } else {
            0
        }
    }

    /// V8InspectorSession implementation.
    pub unsafe fn dispatch_protocol_message(&self, message: StringView, associated_data: StringView) {
        rt::object!(allow_script = AllowJavascriptExecutionScope::construct(self.m_inspector.isolate()));
        let _keep_alive = rt::scoped(KeepSessionAliveScope::new(self.p()));
        rt::scoped!(vector<u8, allocator<u8>>, converted_cbor = vector::<u8, allocator<u8>>::new());
        let cbor: span<u8> = if is_cbor_message(message) {
            self.m().use_binary_protocol = true;
            {
                rt::temp!(t, String16);
                self.m_state.set_boolean(
                    {
                        t.p().construct_from_str(c"use_binary_protocol".p());
                        t.live()
                    },
                    true,
                );
            }
            span::with_first(message.characters8(), message.length())
        } else {
            // We're ignoring the return value of the conversion function
            // intentionally. It means the |parsed_message| below will be nullptr.
            let status = convert_to_cbor(message, converted_cbor.p());
            if !status.ok() {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, DispatchResponse);
                    {
                        let object = self.m_channel.arrow();
                        let send_notification = (*object.cast::<Ptr<ManagedChannelVtable>>()).send_notification;
                        status.to_ascii_string(t.p());
                        DispatchResponse::parse_error(t_2.p(), t.live());
                        send_notification(
                            object.raw(),
                            rt::same_bytes(self.serialize_for_frontend(create_error_notification(t_2.live()))),
                        )
                    }
                }
                return;
            }
            span_from_vector(converted_cbor.p())
        };
        rt::scoped!(string, associated_data_copy = string::new());
        let associated_data_view: string_view = if associated_data.is8_bit() {
            string_view::with_value(associated_data.characters8().cast(), associated_data.length())
        } else {
            {
                rt::object!(String16, t = to_string16(associated_data.p()));
                rt::object!(string, t_2 = t.utf8());
                associated_data_copy.assign_move(t_2);
            }
            associated_data_copy.to_basic_string_view()
        };
        rt::object!(
            dispatchable =
                Dispatchable::construct(cbor, associated_data_view, Ptr::to(&mut rt::scoped(function_28::new()).0))
        );
        if !dispatchable.ok() {
            if !dispatchable.has_call_id() {
                rt::temp!(t, DispatchResponse);
                {
                    let object = self.m_channel.arrow();
                    let send_notification = (*object.cast::<Ptr<ManagedChannelVtable>>()).send_notification;
                    dispatchable.dispatch_error(t.p());
                    send_notification(
                        object.raw(),
                        rt::same_bytes(self.serialize_for_frontend(create_error_notification(t.live()))),
                    )
                }
            } else {
                let object = self.m_channel.arrow();
                rt::temp!(t, DispatchResponse);
                ((*object.cast::<Ptr<ManagedChannelVtable>>()).send_response)(
                    object.raw(),
                    dispatchable.call_id(),
                    rt::same_bytes(self.serialize_for_frontend(create_error_response(dispatchable.call_id(), {
                        dispatchable.dispatch_error(t.p());
                        t.live()
                    }))),
                );
            }
            return;
        }
        self.m_dispatcher.dispatch(dispatchable);
    }
}
