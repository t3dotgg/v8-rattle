// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-inspector-session-impl.cc, src/inspector/v8-inspector-session-impl.h

use crate::gen_::src::inspector::protocol::{Console, Debugger, HeapProfiler, Profiler, Protocol, Schema};
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{Backend, COMMAND_PREFIX, DOMAIN_NAME, Dispatcher, METAINFO_VERSION};
use crate::gen_::src::inspector::protocol::Schema::{Domain, DomainBuilder};
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_inspector::{
    ClientTrustLevel, EvaluateResult, EvaluateResultResultType, ManagedChannel, ManagedChannelVtable, StringView,
    V8ContextInfo, V8EmbedderState, V8InspectorSession, V8InspectorSessionInspectable,
};
use crate::include::v8_isolate::{AllowJavascriptExecutionScope, IsolateScope};
use crate::include::v8_local_handle::{EscapableHandleScope, Local, MaybeLocal};
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::functional::{__policy_storage, function, function_74};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrDictionaryValue, UniquePtrDomain, UniquePtrDomain_2, UniquePtrLocationRangeUniquePtrVector,
    UniquePtrRemoteObject, UniquePtrRemoteObjectId, UniquePtrRemoteObject_2, UniquePtrSearchMatch,
    UniquePtrSerializable, UniquePtrStringBuffer, UniquePtrV8ConsoleAgentImpl, UniquePtrV8DebuggerAgentImpl,
    UniquePtrV8HeapProfilerAgentImpl, UniquePtrV8InspectorSessionInspectable, UniquePtrV8ProfilerAgentImpl,
    UniquePtrV8RuntimeAgentImpl, UniquePtrV8SchemaAgentImpl, UniquePtrValue, allocator, shared_ptr, weak_ptr,
};
use crate::lib::optional::optional;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_109_VALUE, source_location};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{
    VectorDomain, VectorDomain_2, VectorSearchMatch, VectorSearchMatch_2, VectorV8InspectorSessionInspectable,
    VectorV8URLBreakpoint, VectorWasmType,
};
use crate::src::base::logging::check;
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::common::globals::MAX_INT;
use crate::src::debug::debug_interface::{EvaluateGlobalMode, evaluate_global};
use crate::src::inspector::injected_script::{
    InjectedScript, InjectedScriptContextScope, InjectedScriptScope, PromiseHandlerTracker,
};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::remote_object_id::{RemoteObjectId, RemoteObjectIdBase};
use crate::src::inspector::search_util::search_in_text_by_lines_impl;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{
    string_buffer_from, string_buffer_from_u8, string_view_starts_with, to_string16, to_v8_string_string_view,
};
use crate::src::inspector::v8_console_agent_impl::V8ConsoleAgentImpl;
use crate::src::inspector::v8_debugger::{WrapMode, WrapOptions, WrapSerializationOptions};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_schema_agent_impl::V8SchemaAgentImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, UberDispatcher, create_error_notification, create_error_response,
};
use crate::third_party::inspector_protocol::crdtp::frontend_channel::{FrontendChannel, FrontendChannelVtable};
use crate::third_party::inspector_protocol::crdtp::json::{
    convert_cbor_to_json, convert_json_to_cbor, convert_json_to_cbor_u16,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::span_from_vector;
use crate::third_party::inspector_protocol::crdtp::status::Status;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionImpl {
    pub base_v8_inspector_session: V8InspectorSession,
    pub base_frontend_channel: FrontendChannel,
    pub m_context_group_id: i32,
    pub m_session_id: i32,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_channel: BasicPersistent<ManagedChannel, StrongPersistentPolicy>,
    pub m_custom_object_formatter_enabled: bool,
    pub m_dispatcher: UberDispatcher,
    pub m_state: UniquePtrDictionaryValue,
    pub m_runtime_agent: UniquePtrV8RuntimeAgentImpl,
    pub m_debugger_agent: UniquePtrV8DebuggerAgentImpl,
    pub m_heap_profiler_agent: UniquePtrV8HeapProfilerAgentImpl,
    pub m_profiler_agent: UniquePtrV8ProfilerAgentImpl,
    pub m_console_agent: UniquePtrV8ConsoleAgentImpl,
    pub m_schema_agent: UniquePtrV8SchemaAgentImpl,
    pub m_inspected_objects: VectorV8InspectorSessionInspectable,
    pub use_binary_protocol: bool,
    pub m_client_trust_level: ClientTrustLevel,
    pub m_weak_this: weak_ptr<V8InspectorSessionImpl>,
}

/// Turns the weakThis reference into a strong one so nested run loops or
/// synchronous session detachment (e.g., during JS re-entrancy) cannot fully
/// deconstruct the V8 session until any active call (such as
/// dispatchProtocolMessage or forEachSession) fully unwinds from the stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeepSessionAliveScope {
    pub m_this: shared_ptr<V8InspectorSessionImpl>,
}

impl KeepSessionAliveScope {
    #[inline]
    pub unsafe fn new(session: *const V8InspectorSessionImpl) -> Self {
        Self { m_this: weak_ptr::<V8InspectorSessionImpl>::lock(&raw const (*session).m_weak_this) }
    }
}

impl rt::Destroy for KeepSessionAliveScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeepSessionAliveScope) { KeepSessionAliveScope::destroy(this) }
}

impl V8InspectorSessionImpl {
    #[inline]
    pub unsafe fn inspector(this: *const Self) -> *mut V8InspectorImpl { (*this).m_inspector }

    #[inline]
    pub unsafe fn console_agent(this: *mut Self) -> *mut V8ConsoleAgentImpl { (*this).m_console_agent.get() }

    #[inline]
    pub unsafe fn debugger_agent(this: *mut Self) -> *mut V8DebuggerAgentImpl { (*this).m_debugger_agent.get() }

    #[inline]
    pub unsafe fn profiler_agent(this: *mut Self) -> *mut V8ProfilerAgentImpl { (*this).m_profiler_agent.get() }

    #[inline]
    pub unsafe fn runtime_agent(this: *mut Self) -> *mut V8RuntimeAgentImpl { (*this).m_runtime_agent.get() }

    #[inline]
    pub unsafe fn heap_profiler_agent(this: *mut Self) -> *mut V8HeapProfilerAgentImpl {
        (*this).m_heap_profiler_agent.get()
    }

    #[inline]
    pub unsafe fn context_group_id(this: *const Self) -> i32 { (*this).m_context_group_id }

    #[inline]
    pub unsafe fn session_id(this: *const Self) -> i32 { (*this).m_session_id }
}

impl KeepSessionAliveScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<V8InspectorSessionImpl>>::destroy(&raw mut (*this).m_this); }
}

impl V8InspectorSessionImpl {
    pub const INSPECTED_OBJECT_BUFFER_SIZE: u32 = 5;

    #[inline]
    pub unsafe fn client_trust_level(this: *const Self) -> ClientTrustLevel { (*this).m_client_trust_level }

    #[inline]
    pub unsafe fn set_weak_this(this: *mut Self, mut weak_this: weak_ptr<Self>) {
        let _weak_this = rt::guard(&raw mut weak_this);
        weak_ptr::<Self>::assign_move(&raw mut (*this).m_weak_this, &raw mut weak_this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionImplVtable {
    pub destroy: unsafe fn(*mut V8InspectorSessionImpl),
    pub delete: unsafe fn(*mut V8InspectorSessionImpl),
    pub add_inspected_object: unsafe fn(*mut V8InspectorSessionImpl, usize),
    pub dispatch_protocol_message: unsafe fn(*mut V8InspectorSessionImpl, StringView, StringView),
    pub state: unsafe fn(*mut VectorWasmType, *mut V8InspectorSessionImpl),
    pub supported_domains: unsafe fn(*mut VectorDomain, *mut V8InspectorSessionImpl),
    pub schedule_pause_on_next_statement: unsafe fn(*mut V8InspectorSessionImpl, StringView, StringView),
    pub cancel_pause_on_next_statement: unsafe fn(*mut V8InspectorSessionImpl),
    pub break_program: unsafe fn(*mut V8InspectorSessionImpl, StringView, StringView),
    pub set_skip_all_pauses: unsafe fn(*mut V8InspectorSessionImpl, bool),
    pub set_skip_all_pauses_for_internal_use: unsafe fn(*mut V8InspectorSessionImpl, bool),
    pub resume: unsafe fn(*mut V8InspectorSessionImpl, bool),
    pub step_over: unsafe fn(*mut V8InspectorSessionImpl),
    pub search_in_text_by_lines:
        unsafe fn(*mut VectorSearchMatch, *mut V8InspectorSessionImpl, StringView, StringView, bool, bool),
    pub wrap_object: unsafe fn(*mut V8InspectorSessionImpl, usize, usize, StringView, bool) -> UniquePtrRemoteObject,
    pub unwrap_object: unsafe fn(
        *mut V8InspectorSessionImpl,
        *mut UniquePtrStringBuffer,
        StringView,
        *mut Local<Value>,
        *mut Local<Context>,
        *mut UniquePtrStringBuffer,
    ) -> bool,
    pub release_object_group: unsafe fn(*mut V8InspectorSessionImpl, StringView),
    pub trigger_precise_coverage_delta_update: unsafe fn(*mut V8InspectorSessionImpl, StringView),
    pub evaluate: unsafe fn(*mut V8InspectorSessionImpl, usize, StringView, bool) -> EvaluateResult,
    pub stop: unsafe fn(*mut V8InspectorSessionImpl),
    pub send_protocol_response: unsafe fn(*mut V8InspectorSessionImpl, i32, usize),
    pub send_protocol_notification: unsafe fn(*mut V8InspectorSessionImpl, usize),
    pub flush_protocol_notifications: unsafe fn(*mut V8InspectorSessionImpl),
}

pub static V8_INSPECTOR_SESSION_IMPL_VTABLE: rt::Const<(
    rt::VTable<V8InspectorSessionImplVtable>,
    rt::VTable<FrontendChannelVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorSessionImplVtable {
            destroy: V8InspectorSessionImpl::destroy,
            delete: |p0| unsafe {
                V8InspectorSessionImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            add_inspected_object: |p0, p1| unsafe {
                V8InspectorSessionImpl::add_inspected_object(p0, rt::same_bytes(p1))
            },
            dispatch_protocol_message: V8InspectorSessionImpl::dispatch_protocol_message,
            state: V8InspectorSessionImpl::state,
            supported_domains: V8InspectorSessionImpl::supported_domains,
            schedule_pause_on_next_statement: V8InspectorSessionImpl::schedule_pause_on_next_statement,
            cancel_pause_on_next_statement: V8InspectorSessionImpl::cancel_pause_on_next_statement,
            break_program: V8InspectorSessionImpl::break_program,
            set_skip_all_pauses: V8InspectorSessionImpl::set_skip_all_pauses,
            set_skip_all_pauses_for_internal_use: V8InspectorSessionImpl::set_skip_all_pauses_for_internal_use,
            resume: V8InspectorSessionImpl::resume,
            step_over: V8InspectorSessionImpl::step_over,
            search_in_text_by_lines: V8InspectorSessionImpl::search_in_text_by_lines,
            wrap_object: |p0, p1, p2, p3, p4| unsafe {
                V8InspectorSessionImpl::wrap_object(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
            },
            unwrap_object: V8InspectorSessionImpl::unwrap_object_string_buffer,
            release_object_group: V8InspectorSessionImpl::release_object_group,
            trigger_precise_coverage_delta_update: V8InspectorSessionImpl::trigger_precise_coverage_delta_update,
            evaluate: |p0, p1, p2, p3| unsafe { V8InspectorSessionImpl::evaluate(p0, rt::same_bytes(p1), p2, p3) },
            stop: V8InspectorSessionImpl::stop,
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

pub unsafe fn is_cbor_message(msg: StringView) -> bool {
    if !StringView::is8_bit(&raw const msg) || StringView::length(&raw const msg) < 3 {
        return false;
    }
    let bytes = StringView::characters8(&raw const msg);
    *bytes.add(0) == 0xd8 && (*bytes.add(1) == 0x5a || (*bytes.add(1) == 0x18 && *bytes.add(2) == 0x5a))
}

pub unsafe fn convert_to_cbor(state: StringView, cbor: *mut VectorWasmType) -> Status {
    if StringView::is8_bit(&raw const state) {
        convert_json_to_cbor(
            span::<u8, *const u8>::with_first(
                StringView::characters8(&raw const state),
                StringView::length(&raw const state),
            ),
            cbor,
        )
    } else {
        convert_json_to_cbor_u16(
            span::<u16, *const u16>::with_first(
                StringView::characters16(&raw const state),
                StringView::length(&raw const state),
            ),
            cbor,
        )
    }
}

pub unsafe fn parse_state(state: StringView) -> UniquePtrDictionaryValue {
    rt::scoped!(VectorWasmType, converted = VectorWasmType::new());
    let mut cbor = span::<u8, *const u8>::new();
    if is_cbor_message(state) {
        cbor = span::<u8, *const u8>::with_first(
            StringView::characters8(&raw const state),
            StringView::length(&raw const state),
        );
    } else if convert_to_cbor(state, &raw mut converted).ok() {
        cbor = span_from_vector::<u8>(&raw const converted);
    }
    if !cbor.empty() {
        rt::scoped!(UniquePtrValue, value = Protocol::Value::parse_binary(cbor.data(), cbor.size()));
        let mut dictionary_value = DictionaryValue::cast_unique_ptr(UniquePtrValue::new_move(&raw mut value));
        let _dictionary_value = rt::guard(&raw mut dictionary_value);
        if dictionary_value.to_bool() {
            core::mem::forget(_dictionary_value);
            return dictionary_value;
        }
    }
    DictionaryValue::create()
}

impl V8InspectorSession {
    /// Dispatching protocol messages.
    pub unsafe fn can_dispatch_method(method: StringView) -> bool {
        string_view_starts_with(&raw const method, COMMAND_PREFIX.p() as *const i8)
            || string_view_starts_with(&raw const method, Debugger::COMMAND_PREFIX.p() as *const i8)
            || string_view_starts_with(&raw const method, Profiler::COMMAND_PREFIX.p() as *const i8)
            || string_view_starts_with(&raw const method, HeapProfiler::COMMAND_PREFIX.p() as *const i8)
            || string_view_starts_with(&raw const method, Console::COMMAND_PREFIX.p() as *const i8)
            || string_view_starts_with(&raw const method, Schema::COMMAND_PREFIX.p() as *const i8)
    }
}

impl V8ContextInfo {
    pub unsafe fn execution_context_id(context: Local<Context>) -> i32 {
        InspectedContext::context_id_with_context(context)
    }
}

impl V8InspectorSessionImpl {
    pub unsafe fn create(
        inspector: *mut V8InspectorImpl,
        context_group_id: i32,
        session_id: i32,
        channel: *mut ManagedChannel,
        state: StringView,
        client_trust_level: ClientTrustLevel,
        mut debugger_barrier: shared_ptr<V8DebuggerBarrier>,
        embedder_state: *mut V8EmbedderState,
    ) -> *mut Self {
        let _debugger_barrier = rt::guard(&raw mut debugger_barrier);
        {
            rt::temp!(t, V8EmbedderState);
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::construct(
                p,
                inspector,
                context_group_id,
                session_id,
                channel,
                state,
                client_trust_level,
                <shared_ptr<V8DebuggerBarrier>>::new_move(&raw mut debugger_barrier),
                {
                    *t.p() = V8EmbedderState::new_move(embedder_state);
                    t.live()
                },
            );
            p
        }
    }

    pub unsafe fn construct(
        this: *mut Self,
        inspector: *mut V8InspectorImpl,
        context_group_id: i32,
        session_id: i32,
        channel: *mut ManagedChannel,
        saved_state: StringView,
        client_trust_level: ClientTrustLevel,
        mut debugger_barrier: shared_ptr<V8DebuggerBarrier>,
        embedder_state: *mut V8EmbedderState,
    ) {
        let _debugger_barrier = rt::guard(&raw mut debugger_barrier);
        *(this as *mut V8InspectorSession) = V8InspectorSession::new();
        (*this).base_frontend_channel = FrontendChannel::new();
        (*this).base_v8_inspector_session.vptr =
            &raw const V8_INSPECTOR_SESSION_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_frontend_channel.vptr = &raw const V8_INSPECTOR_SESSION_IMPL_VTABLE.0.1.slots as *const rt::Table;
        (*this).m_context_group_id = context_group_id;
        (*this).m_session_id = session_id;
        (*this).m_inspector = inspector;
        BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::construct_managed_channel(
            &raw mut (*this).m_channel,
            channel,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_109_VALUE.p() }),
        );
        (*this).m_custom_object_formatter_enabled = false;
        UberDispatcher::construct(&raw mut (*this).m_dispatcher, &raw mut (*this).base_frontend_channel);
        (*this).m_state = parse_state(saved_state);
        (*this).m_runtime_agent = UniquePtrV8RuntimeAgentImpl::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        (*this).m_debugger_agent = UniquePtrV8DebuggerAgentImpl::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        (*this).m_heap_profiler_agent =
            UniquePtrV8HeapProfilerAgentImpl::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        (*this).m_profiler_agent = UniquePtrV8ProfilerAgentImpl::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        (*this).m_console_agent = UniquePtrV8ConsoleAgentImpl::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        (*this).m_schema_agent = UniquePtrV8SchemaAgentImpl::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        (*this).m_inspected_objects = VectorV8InspectorSessionInspectable::new();
        (*this).use_binary_protocol = false;
        (*this).m_client_trust_level = client_trust_level;
        (*this).m_weak_this = weak_ptr::<Self>::new();
        {
            rt::temp!(t, String16);
            DictionaryValue::get_boolean(
                (*this).m_state.arrow(),
                {
                    String16::construct_from_str(t.p(), c"use_binary_protocol".as_ptr());
                    t.live()
                },
                &raw mut (*this).use_binary_protocol,
            );
        }
        {
            rt::temp!(t, String16);
            let p = rt::operator_new(size_of::<V8RuntimeAgentImpl>()) as *mut V8RuntimeAgentImpl;
            String16::construct_from_str(t.p(), DOMAIN_NAME.p() as *const i8);
            V8RuntimeAgentImpl::construct(
                p,
                this,
                &raw mut (*this).base_frontend_channel,
                Self::agent_state(this, t.live()),
                <shared_ptr<V8DebuggerBarrier>>::new_move(&raw mut debugger_barrier),
            );
            UniquePtrV8RuntimeAgentImpl::reset_v8_runtime_agent_impl(&raw mut (*this).m_runtime_agent, p);
        }
        Dispatcher::wire(&raw mut (*this).m_dispatcher, (*this).m_runtime_agent.get() as *mut Backend);
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, VectorV8URLBreakpoint);
            let p = rt::operator_new(size_of::<V8DebuggerAgentImpl>()) as *mut V8DebuggerAgentImpl;
            String16::construct_from_str(t.p(), Debugger::DOMAIN_NAME.p() as *const i8);
            V8DebuggerAgentImpl::construct(
                p,
                this,
                &raw mut (*this).base_frontend_channel,
                Self::agent_state(this, t.live()),
                {
                    *t_2.p() = VectorV8URLBreakpoint::new_move(&raw mut (*embedder_state).url_breakpoints);
                    t_2.live()
                },
            );
            UniquePtrV8DebuggerAgentImpl::reset_v8_debugger_agent_impl(&raw mut (*this).m_debugger_agent, p);
        }
        Debugger::Dispatcher::wire(
            &raw mut (*this).m_dispatcher,
            (*this).m_debugger_agent.get() as *mut Debugger::Backend,
        );
        {
            rt::temp!(t, String16);
            let p = rt::operator_new(size_of::<V8ConsoleAgentImpl>()) as *mut V8ConsoleAgentImpl;
            String16::construct_from_str(t.p(), Console::DOMAIN_NAME.p() as *const i8);
            V8ConsoleAgentImpl::construct(
                p,
                this,
                &raw mut (*this).base_frontend_channel,
                Self::agent_state(this, t.live()),
            );
            UniquePtrV8ConsoleAgentImpl::reset_v8_console_agent_impl(&raw mut (*this).m_console_agent, p);
        }
        Console::Dispatcher::wire(
            &raw mut (*this).m_dispatcher,
            (*this).m_console_agent.get() as *mut Console::Backend,
        );
        if matches!((*this).m_client_trust_level, ClientTrustLevel::FullyTrusted) {
            {
                rt::temp!(t, String16);
                let p = rt::operator_new(size_of::<V8ProfilerAgentImpl>()) as *mut V8ProfilerAgentImpl;
                String16::construct_from_str(t.p(), Profiler::DOMAIN_NAME.p() as *const i8);
                V8ProfilerAgentImpl::construct(
                    p,
                    this,
                    &raw mut (*this).base_frontend_channel,
                    Self::agent_state(this, t.live()),
                );
                UniquePtrV8ProfilerAgentImpl::reset_v8_profiler_agent_impl(&raw mut (*this).m_profiler_agent, p);
            }
            Profiler::Dispatcher::wire(
                &raw mut (*this).m_dispatcher,
                (*this).m_profiler_agent.get() as *mut Profiler::Backend,
            );
            {
                rt::temp!(t, String16);
                let p = rt::operator_new(size_of::<V8HeapProfilerAgentImpl>()) as *mut V8HeapProfilerAgentImpl;
                String16::construct_from_str(t.p(), HeapProfiler::DOMAIN_NAME.p() as *const i8);
                V8HeapProfilerAgentImpl::construct(
                    p,
                    this,
                    &raw mut (*this).base_frontend_channel,
                    Self::agent_state(this, t.live()),
                );
                UniquePtrV8HeapProfilerAgentImpl::reset_v8_heap_profiler_agent_impl(
                    &raw mut (*this).m_heap_profiler_agent,
                    p,
                );
            }
            HeapProfiler::Dispatcher::wire(
                &raw mut (*this).m_dispatcher,
                (*this).m_heap_profiler_agent.get() as *mut HeapProfiler::Backend,
            );
            {
                rt::temp!(t, String16);
                let p = rt::operator_new(size_of::<V8SchemaAgentImpl>()) as *mut V8SchemaAgentImpl;
                String16::construct_from_str(t.p(), Schema::DOMAIN_NAME.p() as *const i8);
                V8SchemaAgentImpl::construct(
                    p,
                    this,
                    &raw mut (*this).base_frontend_channel,
                    Self::agent_state(this, t.live()),
                );
                UniquePtrV8SchemaAgentImpl::reset_v8_schema_agent_impl(&raw mut (*this).m_schema_agent, p);
            }
            Schema::Dispatcher::wire(
                &raw mut (*this).m_dispatcher,
                (*this).m_schema_agent.get() as *mut Schema::Backend,
            );
        }
    }

    pub unsafe fn restore(this: *mut Self, saved_state: StringView) {
        if StringView::length(&raw const saved_state) != 0 {
            V8RuntimeAgentImpl::restore((*this).m_runtime_agent.arrow());
            V8DebuggerAgentImpl::restore((*this).m_debugger_agent.arrow());
            if (*this).m_heap_profiler_agent.to_bool() {
                V8HeapProfilerAgentImpl::restore((*this).m_heap_profiler_agent.arrow());
            }
            if (*this).m_profiler_agent.to_bool() {
                V8ProfilerAgentImpl::restore((*this).m_profiler_agent.arrow());
            }
            V8ConsoleAgentImpl::restore((*this).m_console_agent.arrow());
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_v8_inspector_session.vptr =
            &raw const V8_INSPECTOR_SESSION_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_frontend_channel.vptr = &raw const V8_INSPECTOR_SESSION_IMPL_VTABLE.0.1.slots as *const rt::Table;
        {
            let _scope = rt::scoped(IsolateScope::new(V8InspectorImpl::isolate((*this).m_inspector)));
            Self::discard_injected_scripts(this);
            {
                rt::temp!(t, DispatchResponse);
                let object = (*this).m_console_agent.arrow();
                V8ConsoleAgentImpl::disable(t.p(), object);
                t.live();
            }
            if (*this).m_profiler_agent.to_bool() {
                {
                    rt::temp!(t, DispatchResponse);
                    let object = (*this).m_profiler_agent.arrow();
                    V8ProfilerAgentImpl::disable(t.p(), object);
                    t.live();
                }
            }
            if (*this).m_heap_profiler_agent.to_bool() {
                {
                    rt::temp!(t, DispatchResponse);
                    let object = (*this).m_heap_profiler_agent.arrow();
                    V8HeapProfilerAgentImpl::disable(t.p(), object);
                    t.live();
                }
            }
            {
                rt::temp!(t, DispatchResponse);
                let object = (*this).m_debugger_agent.arrow();
                V8DebuggerAgentImpl::disable(t.p(), object);
                t.live();
            }
            {
                rt::temp!(t, DispatchResponse);
                let object = (*this).m_runtime_agent.arrow();
                V8RuntimeAgentImpl::disable(t.p(), object);
                t.live();
            }
            V8InspectorImpl::disconnect((*this).m_inspector, this);
        }
        weak_ptr::<Self>::destroy(&raw mut (*this).m_weak_this);
        VectorV8InspectorSessionInspectable::destroy_2(&raw mut (*this).m_inspected_objects);
        UniquePtrV8SchemaAgentImpl::destroy::<(), (), ()>(&raw mut (*this).m_schema_agent);
        UniquePtrV8ConsoleAgentImpl::destroy::<(), (), ()>(&raw mut (*this).m_console_agent);
        UniquePtrV8ProfilerAgentImpl::destroy::<(), (), ()>(&raw mut (*this).m_profiler_agent);
        UniquePtrV8HeapProfilerAgentImpl::destroy::<(), (), ()>(&raw mut (*this).m_heap_profiler_agent);
        UniquePtrV8DebuggerAgentImpl::destroy::<(), (), ()>(&raw mut (*this).m_debugger_agent);
        UniquePtrV8RuntimeAgentImpl::destroy::<(), (), ()>(&raw mut (*this).m_runtime_agent);
        UniquePtrDictionaryValue::destroy::<(), (), ()>(&raw mut (*this).m_state);
        UberDispatcher::destroy(&raw mut (*this).m_dispatcher);
        BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::destroy(&raw mut (*this).m_channel);
        FrontendChannel::destroy(&raw mut (*this).base_frontend_channel);
        V8InspectorSession::destroy(this as *mut V8InspectorSession);
    }

    pub unsafe fn agent_state(this: *mut Self, name: *const String16) -> *mut DictionaryValue {
        let mut state = DictionaryValue::get_object((*this).m_state.arrow(), name);
        if state.is_null() {
            rt::scoped!(UniquePtrDictionaryValue, new_state = DictionaryValue::create());
            state = new_state.get();
            DictionaryValue::set_object(
                (*this).m_state.arrow(),
                name,
                UniquePtrDictionaryValue::new_move(&raw mut new_state),
            );
        }
        state
    }

    pub unsafe fn serialize_for_frontend(this: *mut Self, mut message: UniquePtrSerializable) -> UniquePtrStringBuffer {
        let _message = rt::guard(&raw mut message);
        rt::object!(VectorWasmType, cbor = Serializable::serialize(message.arrow()));
        if (*this).use_binary_protocol {
            return string_buffer_from_u8(&mut rt::scoped(VectorWasmType::new_move(cbor)).0);
        }
        rt::scoped!(VectorWasmType, json = VectorWasmType::new());
        check!(
            convert_cbor_to_json(span_from_vector::<u8>(cbor), &raw mut json).ok(),
            c"ConvertCBORToJSON(SpanFrom(cbor), &json).ok()"
        );
        string_buffer_from_u8(&mut rt::scoped(VectorWasmType::new_move(&raw mut json)).0)
    }

    /// protocol::FrontendChannel implementation.
    pub unsafe fn send_protocol_response(this: *mut Self, call_id: i32, mut message: UniquePtrSerializable) {
        let _message = rt::guard(&raw mut message);
        let object = BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(&raw const (*this).m_channel);
        ((**(object as *const *const ManagedChannelVtable)).send_response)(
            object,
            call_id,
            rt::same_bytes(Self::serialize_for_frontend(this, UniquePtrSerializable::new_move(&raw mut message))),
        );
    }

    pub unsafe fn send_protocol_notification(this: *mut Self, mut message: UniquePtrSerializable) {
        let _message = rt::guard(&raw mut message);
        let object = BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(&raw const (*this).m_channel);
        ((**(object as *const *const ManagedChannelVtable)).send_notification)(
            object,
            rt::same_bytes(Self::serialize_for_frontend(this, UniquePtrSerializable::new_move(&raw mut message))),
        );
    }

    pub unsafe fn flush_protocol_notifications(this: *mut Self) {
        let object = BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(&raw const (*this).m_channel);
        ((**(object as *const *const ManagedChannelVtable)).flush_protocol_notifications)(object);
    }

    pub unsafe fn reset(this: *mut Self) {
        V8DebuggerAgentImpl::reset((*this).m_debugger_agent.arrow());
        V8RuntimeAgentImpl::reset((*this).m_runtime_agent.arrow());
        Self::discard_injected_scripts(this);
    }

    pub unsafe fn discard_injected_scripts(this: *mut Self) {
        VectorV8InspectorSessionInspectable::clear_2(&raw mut (*this).m_inspected_objects);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardInjectedScriptsClosure {
    pub session_id: *mut i32,
}

impl DiscardInjectedScriptsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        InspectedContext::discard_injected_script(context, *(*this).session_id);
    }
}

impl Call<*mut InspectedContext, ()> for DiscardInjectedScriptsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        DiscardInjectedScriptsClosure::call(this, context)
    }
}

impl V8InspectorSessionImpl {
    pub unsafe fn find_injected_script(
        ret: *mut DispatchResponse,
        this: *mut Self,
        context_id: i32,
        injected_script: *mut shared_ptr<InjectedScript>,
        inspected_context: *mut shared_ptr<InspectedContext>,
    ) {
        <shared_ptr<InjectedScript>>::assign_move(
            injected_script,
            &mut rt::scoped(<shared_ptr<InjectedScript>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        rt::scoped!(
            shared_ptr<InspectedContext>,
            context = V8InspectorImpl::get_context_with_context_id(
                (*this).m_inspector,
                (*this).m_context_group_id,
                context_id
            )
        );
        if !context.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Cannot find context with specified id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        <shared_ptr<InjectedScript>>::assign_move(
            injected_script,
            &mut rt::scoped(InspectedContext::get_injected_script(context.arrow(), (*this).m_session_id)).0,
        );
        if !(*injected_script).to_bool() {
            <shared_ptr<InjectedScript>>::assign_move(
                injected_script,
                &mut rt::scoped(InspectedContext::create_injected_script(context.arrow(), (*this).m_session_id)).0,
            );
            if (*this).m_custom_object_formatter_enabled {
                InjectedScript::set_custom_object_formatter_enabled((*injected_script).arrow(), true);
            }
        }
        if !inspected_context.is_null() {
            <shared_ptr<InspectedContext>>::assign(inspected_context, context);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn isolate_id(this: *const Self) -> usize {
        if matches!((*this).m_client_trust_level, ClientTrustLevel::FullyTrusted) {
            V8InspectorImpl::isolate_id((*this).m_inspector)
        } else {
            0
        }
    }

    pub unsafe fn find_injected_script_remote_object_id_base(
        ret: *mut DispatchResponse,
        this: *mut Self,
        object_id: *mut RemoteObjectIdBase,
        injected_script: *mut shared_ptr<InjectedScript>,
        inspected_context: *mut shared_ptr<InspectedContext>,
    ) {
        if (*object_id).isolate_id() != Self::isolate_id(this) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Cannot find context with specified id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        Self::find_injected_script(ret, this, (*object_id).context_id(), injected_script, inspected_context);
    }

    pub unsafe fn release_object_group(this: *mut Self, object_group: StringView) {
        {
            rt::temp!(t, String16);
            to_string16(t.p(), &raw const object_group);
            Self::release_object_group_string16(this, t.live());
        }
    }

    pub unsafe fn release_object_group_string16(this: *mut Self, object_group: *const String16) {
        let mut session_id = (*this).m_session_id;
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectedContext>);
            V8InspectorImpl::for_each_context((*this).m_inspector, (*this).m_context_group_id, {
                function::<*const __policy_storage, *mut InspectedContext>::construct::<ReleaseObjectGroupClosure>(
                    t.p(),
                    ReleaseObjectGroupClosure { object_group, session_id: &raw mut session_id },
                );
                t.live()
            });
        }
        if !String16::is_empty(object_group) {
            PromiseHandlerTracker::make_weak_for_object_group(
                V8InspectorImpl::promise_handler_tracker((*this).m_inspector),
                (*this).m_session_id,
                object_group,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleaseObjectGroupClosure {
    pub object_group: *const String16,
    pub session_id: *mut i32,
}

impl ReleaseObjectGroupClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        rt::scoped!(
            shared_ptr<InjectedScript>,
            injected_script = InspectedContext::get_injected_script(context, *(*this).session_id)
        );
        if injected_script.to_bool() {
            InjectedScript::release_object_group(injected_script.arrow(), (*this).object_group);
        }
    }
}

impl Call<*mut InspectedContext, ()> for ReleaseObjectGroupClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, context: *mut InspectedContext) { ReleaseObjectGroupClosure::call(this, context) }
}

impl V8InspectorSessionImpl {
    pub unsafe fn unwrap_object_string_buffer(
        this: *mut Self,
        error: *mut UniquePtrStringBuffer,
        object_id: StringView,
        object: *mut Local<Value>,
        context: *mut Local<Context>,
        object_group: *mut UniquePtrStringBuffer,
    ) -> bool {
        rt::object!(object_group_string = String16::construct());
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
                if !object_group.is_null() { object_group_string } else { std::ptr::null_mut::<String16>() },
            );
        }
        let _response = rt::guard(response);
        if DispatchResponse::is_error(response) {
            if !error.is_null() {
                let msg = DispatchResponse::message(response);
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, UniquePtrStringBuffer);
                    String16::from_utf8(t.p(), <basic_string<i8>>::data(msg), <basic_string<i8>>::size(msg));
                    *t_2.p() = string_buffer_from(t.live());
                    UniquePtrStringBuffer::assign_move::<(), ()>(error, t_2.live());
                }
            }
            return false;
        }
        if !object_group.is_null() {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrStringBuffer);
                String16::construct_move(t.p(), object_group_string);
                *t_2.p() = string_buffer_from(t.live());
                UniquePtrStringBuffer::assign_move::<(), ()>(object_group, t_2.live());
            }
        }
        true
    }

    pub unsafe fn unwrap_object(
        ret: *mut DispatchResponse,
        this: *mut Self,
        object_id: *const String16,
        object: *mut Local<Value>,
        context: *mut Local<Context>,
        object_group: *mut String16,
    ) {
        rt::scoped!(UniquePtrRemoteObjectId, remote_id = UniquePtrRemoteObjectId::new());
        rt::object!(DispatchResponse, response = RemoteObjectId::parse(object_id, &raw mut remote_id));
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
        rt::scoped!(shared_ptr<InspectedContext>, inspected_context = <shared_ptr<InspectedContext>>::new());
        {
            rt::temp!(t, DispatchResponse);
            Self::find_injected_script_remote_object_id_base(
                t.p(),
                this,
                remote_id.get() as *mut RemoteObjectIdBase,
                &raw mut injected_script,
                &raw mut inspected_context,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        {
            rt::temp!(t, DispatchResponse);
            InjectedScript::find_object(t.p(), injected_script.arrow(), remote_id.deref(), object);
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        *context = InspectedContext::context(InjectedScript::context(injected_script.arrow()));
        if !object_group.is_null() {
            {
                rt::temp!(t, String16);
                InjectedScript::object_group_name(t.p(), injected_script.arrow(), remote_id.deref());
                String16::assign_move(object_group, t.live());
            }
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn wrap_object(
        this: *mut Self,
        context: Local<Context>,
        value: Local<Value>,
        group_name: StringView,
        generate_preview: bool,
    ) -> UniquePtrRemoteObject {
        rt::temp!(t, String16);
        rt::temp!(t_2, UniquePtrRemoteObject_2);
        to_string16(t.p(), &raw const group_name);
        *t_2.p() = Self::wrap_object_string16(this, context, value, t.live(), generate_preview);
        UniquePtrRemoteObject::from_unique_ptr_remote_object(t_2.live())
    }

    pub unsafe fn wrap_object_string16(
        this: *mut Self,
        context: Local<Context>,
        value: Local<Value>,
        group_name: *const String16,
        generate_preview: bool,
    ) -> UniquePtrRemoteObject_2 {
        rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
        rt::scoped!(shared_ptr<InspectedContext>, inspected_context = <shared_ptr<InspectedContext>>::new());
        {
            rt::temp!(t, DispatchResponse);
            Self::find_injected_script(
                t.p(),
                this,
                InspectedContext::context_id_with_context(context),
                &raw mut injected_script,
                &raw mut inspected_context,
            );
            t.live();
        }
        if !injected_script.to_bool() {
            return UniquePtrRemoteObject_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::scoped!(UniquePtrRemoteObject_2, result = UniquePtrRemoteObject_2::new());
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, WrapOptions);
            rt::temp!(t_3, WrapOptions);
            rt::temp!(t_2, WrapOptions);
            InjectedScript::wrap_object(
                response,
                injected_script.arrow(),
                value,
                group_name,
                {
                    if generate_preview {
                        WrapOptions::construct_move(t_2.p(), {
                            *t.p() = WrapOptions {
                                mode: WrapMode::Preview,
                                serialization_options: WrapSerializationOptions {
                                    max_depth: MAX_INT,
                                    additional_parameters: Global::<Object>::new(),
                                },
                            };
                            t.live()
                        });
                    } else {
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
                    }
                    t_2.live()
                },
                &raw mut result,
            );
        }
        let _response = rt::guard(response);
        // Wrapping can fail after the remote object was partially built, e.g. when a
        // custom formatter terminated execution. Don't return the partial result in
        // that case, so that callers don't continue to call into V8.
        if !DispatchResponse::is_success(response) {
            return UniquePtrRemoteObject_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        UniquePtrRemoteObject_2::new_move(&raw mut result)
    }

    pub unsafe fn wrap_table(
        this: *mut Self,
        context: Local<Context>,
        table: Local<Object>,
        columns: MaybeLocal<Array>,
    ) -> UniquePtrRemoteObject_2 {
        rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
        rt::scoped!(shared_ptr<InspectedContext>, inspected_context = <shared_ptr<InspectedContext>>::new());
        {
            rt::temp!(t, DispatchResponse);
            Self::find_injected_script(
                t.p(),
                this,
                InspectedContext::context_id_with_context(context),
                &raw mut injected_script,
                &raw mut inspected_context,
            );
            t.live();
        }
        if !injected_script.to_bool() {
            return UniquePtrRemoteObject_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        InjectedScript::wrap_table(injected_script.arrow(), table, columns)
    }

    pub unsafe fn set_custom_object_formatter_enabled(this: *mut Self, mut enabled: bool) {
        (*this).m_custom_object_formatter_enabled = enabled;
        let mut session_id = (*this).m_session_id;
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectedContext>);
            V8InspectorImpl::for_each_context((*this).m_inspector, (*this).m_context_group_id, {
                function::<*const __policy_storage, *mut InspectedContext>::construct::<
                    SetCustomObjectFormatterEnabledClosure,
                >(
                    t.p(),
                    SetCustomObjectFormatterEnabledClosure {
                        enabled: &raw mut enabled,
                        session_id: &raw mut session_id,
                    },
                );
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetCustomObjectFormatterEnabledClosure {
    pub enabled: *mut bool,
    pub session_id: *mut i32,
}

impl SetCustomObjectFormatterEnabledClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        rt::scoped!(
            shared_ptr<InjectedScript>,
            injected_script = InspectedContext::get_injected_script(context, *(*this).session_id)
        );
        if injected_script.to_bool() {
            InjectedScript::set_custom_object_formatter_enabled(injected_script.arrow(), *(*this).enabled);
        }
    }
}

impl Call<*mut InspectedContext, ()> for SetCustomObjectFormatterEnabledClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        SetCustomObjectFormatterEnabledClosure::call(this, context)
    }
}

impl V8InspectorSessionImpl {
    pub unsafe fn report_all_contexts(this: *mut Self, mut agent: *mut V8RuntimeAgentImpl) {
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectedContext>);
            V8InspectorImpl::for_each_context((*this).m_inspector, (*this).m_context_group_id, {
                function::<*const __policy_storage, *mut InspectedContext>::construct::<ReportAllContextsClosure>(
                    t.p(),
                    ReportAllContextsClosure { agent: &raw mut agent },
                );
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportAllContextsClosure {
    pub agent: *mut *mut V8RuntimeAgentImpl,
}

impl ReportAllContextsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        V8RuntimeAgentImpl::report_execution_context_created(*(*this).agent, context);
    }
}

impl Call<*mut InspectedContext, ()> for ReportAllContextsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, context: *mut InspectedContext) { ReportAllContextsClosure::call(this, context) }
}

impl V8InspectorSessionImpl {
    /// V8InspectorSession implementation.
    pub unsafe fn dispatch_protocol_message(this: *mut Self, message: StringView, associated_data: StringView) {
        rt::object!(
            allow_script = AllowJavascriptExecutionScope::construct(V8InspectorImpl::isolate((*this).m_inspector))
        );
        let _keep_alive = rt::scoped(KeepSessionAliveScope::new(this));
        rt::scoped!(VectorWasmType, converted_cbor = VectorWasmType::new());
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
                    rt::temp!(t, basic_string<i8>);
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
        rt::object!(basic_string<i8>, associated_data_copy = <basic_string<i8>>::construct());
        let associated_data_view: basic_string_view<i8, CharTraitsI8> =
            if StringView::is8_bit(&raw const associated_data) {
                basic_string_view::<i8, CharTraitsI8>::with_s(
                    StringView::characters8(&raw const associated_data) as *const i8,
                    StringView::length(&raw const associated_data),
                )
            } else {
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, basic_string<i8>);
                    String16::utf8(t_2.p(), {
                        to_string16(t.p(), &raw const associated_data);
                        t.live()
                    });
                    <basic_string<i8>>::assign_move(associated_data_copy, t_2.live());
                }
                <basic_string<i8>>::to_string_view(associated_data_copy)
            };
        rt::object!(
            dispatchable = Dispatchable::construct(cbor, associated_data_view, &mut rt::scoped(function_74::new()).0)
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

    pub unsafe fn state(ret: *mut VectorWasmType, this: *mut Self) {
        Serializable::serialize(ret, (*this).m_state.arrow() as *const Serializable);
    }

    pub unsafe fn supported_domains(ret: *mut VectorDomain, this: *mut Self) {
        rt::object!(VectorDomain_2, domains = Self::supported_domains_impl(this));
        *ret = VectorDomain::new();
        let _result = rt::guard(ret);
        let mut i: usize = 0;
        while i < VectorDomain_2::size(domains) {
            VectorDomain::push_back_move(
                ret,
                &mut rt::scoped(UniquePtrDomain::from_unique_ptr_domain(VectorDomain_2::index(domains, i))).0,
            );
            i += 1;
        }
        core::mem::forget(_result);
    }

    pub unsafe fn supported_domains_impl(ret: *mut VectorDomain_2, this: *mut Self) {
        *ret = VectorDomain_2::new();
        let _result = rt::guard(ret);
        {
            rt::temp!(t, DomainBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, UniquePtrDomain_2);
            *t.p() = Domain::create();
            *t_4.p() = DomainBuilder::<6>::build(DomainBuilder::<2>::set_version(
                DomainBuilder::<0>::set_name(t.live(), {
                    String16::construct_from_str(t_3.p(), DOMAIN_NAME.p() as *const i8);
                    t_3.live()
                }),
                {
                    String16::construct_from_str(t_2.p(), METAINFO_VERSION.p() as *const i8);
                    t_2.live()
                },
            ));
            VectorDomain_2::push_back_move(ret, t_4.live());
        }
        {
            rt::temp!(t, DomainBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, UniquePtrDomain_2);
            *t.p() = Domain::create();
            *t_4.p() = DomainBuilder::<6>::build(DomainBuilder::<2>::set_version(
                DomainBuilder::<0>::set_name(t.live(), {
                    String16::construct_from_str(t_2.p(), Debugger::DOMAIN_NAME.p() as *const i8);
                    t_2.live()
                }),
                {
                    String16::construct_from_str(t_3.p(), Debugger::METAINFO_VERSION.p() as *const i8);
                    t_3.live()
                },
            ));
            VectorDomain_2::push_back_move(ret, t_4.live());
        }
        if matches!((*this).m_client_trust_level, ClientTrustLevel::FullyTrusted) {
            {
                rt::temp!(t, DomainBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_4, UniquePtrDomain_2);
                *t.p() = Domain::create();
                *t_4.p() = DomainBuilder::<6>::build(DomainBuilder::<2>::set_version(
                    DomainBuilder::<0>::set_name(t.live(), {
                        String16::construct_from_str(t_2.p(), Profiler::DOMAIN_NAME.p() as *const i8);
                        t_2.live()
                    }),
                    {
                        String16::construct_from_str(t_3.p(), Profiler::METAINFO_VERSION.p() as *const i8);
                        t_3.live()
                    },
                ));
                VectorDomain_2::push_back_move(ret, t_4.live());
            }
            {
                rt::temp!(t, DomainBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_4, UniquePtrDomain_2);
                *t.p() = Domain::create();
                *t_4.p() = DomainBuilder::<6>::build(DomainBuilder::<2>::set_version(
                    DomainBuilder::<0>::set_name(t.live(), {
                        String16::construct_from_str(t_2.p(), HeapProfiler::DOMAIN_NAME.p() as *const i8);
                        t_2.live()
                    }),
                    {
                        String16::construct_from_str(t_3.p(), HeapProfiler::METAINFO_VERSION.p() as *const i8);
                        t_3.live()
                    },
                ));
                VectorDomain_2::push_back_move(ret, t_4.live());
            }
            {
                rt::temp!(t, DomainBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_4, UniquePtrDomain_2);
                *t.p() = Domain::create();
                *t_4.p() = DomainBuilder::<6>::build(DomainBuilder::<2>::set_version(
                    DomainBuilder::<0>::set_name(t.live(), {
                        String16::construct_from_str(t_2.p(), Schema::DOMAIN_NAME.p() as *const i8);
                        t_2.live()
                    }),
                    {
                        String16::construct_from_str(t_3.p(), Schema::METAINFO_VERSION.p() as *const i8);
                        t_3.live()
                    },
                ));
                VectorDomain_2::push_back_move(ret, t_4.live());
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn add_inspected_object(this: *mut Self, mut inspectable: UniquePtrV8InspectorSessionInspectable) {
        let _inspectable = rt::guard(&raw mut inspectable);
        VectorV8InspectorSessionInspectable::insert_move_v8_inspector_session_inspectable(
            &raw mut (*this).m_inspected_objects,
            __wrap_iter::<*const UniquePtrV8InspectorSessionInspectable>::from_ptr(
                VectorV8InspectorSessionInspectable::begin(&raw mut (*this).m_inspected_objects),
            ),
            &raw mut inspectable,
        );
        if VectorV8InspectorSessionInspectable::size(&raw const (*this).m_inspected_objects)
            > Self::INSPECTED_OBJECT_BUFFER_SIZE as usize
        {
            VectorV8InspectorSessionInspectable::resize_usize_3(
                &raw mut (*this).m_inspected_objects,
                Self::INSPECTED_OBJECT_BUFFER_SIZE as usize,
            );
        }
    }

    pub unsafe fn inspected_object(this: *mut Self, num: u32) -> *mut V8InspectorSessionInspectable {
        if num as usize >= VectorV8InspectorSessionInspectable::size(&raw const (*this).m_inspected_objects) {
            return std::ptr::null_mut::<V8InspectorSessionInspectable>();
        }
        (*VectorV8InspectorSessionInspectable::index(&raw mut (*this).m_inspected_objects, num as usize)).get()
    }

    pub unsafe fn schedule_pause_on_next_statement(
        this: *mut Self,
        break_reason: StringView,
        break_details: StringView,
    ) {
        rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
        convert_to_cbor(break_details, &raw mut cbor);
        {
            rt::temp!(t, String16);
            V8DebuggerAgentImpl::schedule_pause_on_next_statement(
                (*this).m_debugger_agent.arrow(),
                {
                    to_string16(t.p(), &raw const break_reason);
                    t.live()
                },
                DictionaryValue::cast_unique_ptr(Protocol::Value::parse_binary(
                    VectorWasmType::data(&raw mut cbor),
                    VectorWasmType::size(&raw const cbor),
                )),
            );
        }
    }

    pub unsafe fn cancel_pause_on_next_statement(this: *mut Self) {
        V8DebuggerAgentImpl::cancel_pause_on_next_statement((*this).m_debugger_agent.arrow());
    }

    pub unsafe fn break_program(this: *mut Self, break_reason: StringView, break_details: StringView) {
        rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
        convert_to_cbor(break_details, &raw mut cbor);
        {
            rt::temp!(t, String16);
            V8DebuggerAgentImpl::break_program(
                (*this).m_debugger_agent.arrow(),
                {
                    to_string16(t.p(), &raw const break_reason);
                    t.live()
                },
                DictionaryValue::cast_unique_ptr(Protocol::Value::parse_binary(
                    VectorWasmType::data(&raw mut cbor),
                    VectorWasmType::size(&raw const cbor),
                )),
            );
        }
    }

    pub unsafe fn set_skip_all_pauses(this: *mut Self, skip: bool) {
        {
            rt::temp!(t, DispatchResponse);
            let object = (*this).m_debugger_agent.arrow();
            V8DebuggerAgentImpl::set_skip_all_pauses(t.p(), object, skip);
            t.live();
        }
    }

    pub unsafe fn set_skip_all_pauses_for_internal_use(this: *mut Self, skip: bool) {
        V8DebuggerAgentImpl::set_skip_all_pauses_for_internal_use((*this).m_debugger_agent.arrow(), skip);
    }

    pub unsafe fn resume(this: *mut Self, terminate_on_resume: bool) {
        {
            rt::temp!(t, DispatchResponse);
            let object = (*this).m_debugger_agent.arrow();
            V8DebuggerAgentImpl::resume(t.p(), object, optional::<bool>::from_v_ref(terminate_on_resume));
            t.live();
        }
    }

    pub unsafe fn step_over(this: *mut Self) {
        {
            rt::temp!(t, DispatchResponse);
            let object = (*this).m_debugger_agent.arrow();
            V8DebuggerAgentImpl::step_over(
                t.p(),
                object,
                UniquePtrLocationRangeUniquePtrVector::new(),
                UniquePtrLocationRangeUniquePtrVector::new(),
            );
            t.live();
        }
    }

    pub unsafe fn search_in_text_by_lines(
        ret: *mut VectorSearchMatch,
        this: *mut Self,
        text: StringView,
        query: StringView,
        case_sensitive: bool,
        is_regex: bool,
    ) {
        // TODO(dgozman): search may operate on StringView and avoid copying |text|.
        rt::local!(matches, VectorSearchMatch_2);
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            search_in_text_by_lines_impl(
                matches,
                (*this).m_inspector,
                {
                    to_string16(t.p(), &raw const text);
                    t.live()
                },
                {
                    to_string16(t_2.p(), &raw const query);
                    t_2.live()
                },
                case_sensitive,
                is_regex,
            );
        }
        let _matches = rt::guard(matches);
        *ret = VectorSearchMatch::new();
        let _result = rt::guard(ret);
        let mut i: usize = 0;
        while i < VectorSearchMatch_2::size(matches) {
            VectorSearchMatch::push_back_move(
                ret,
                &mut rt::scoped(UniquePtrSearchMatch::from_unique_ptr_search_match(VectorSearchMatch_2::index(
                    matches, i,
                )))
                .0,
            );
            i += 1;
        }
        core::mem::forget(_result);
    }

    pub unsafe fn trigger_precise_coverage_delta_update(this: *mut Self, occasion: StringView) {
        if (*this).m_profiler_agent.to_bool() {
            {
                rt::temp!(t, String16);
                V8ProfilerAgentImpl::trigger_precise_coverage_delta_update((*this).m_profiler_agent.arrow(), {
                    to_string16(t.p(), &raw const occasion);
                    t.live()
                });
            }
        }
    }

    pub unsafe fn evaluate(
        this: *mut Self,
        context: Local<Context>,
        expression: StringView,
        include_command_line_api: bool,
    ) -> EvaluateResult {
        rt::object!(handle_scope = EscapableHandleScope::construct(V8InspectorImpl::isolate((*this).m_inspector)));
        rt::object!(
            scope = InjectedScriptContextScope::construct(this, InspectedContext::context_id_with_context(context))
        );
        if {
            rt::temp!(t, DispatchResponse);
            InjectedScriptScope::initialize(t.p(), scope as *mut InjectedScriptScope);
            !DispatchResponse::is_success(t.live())
        } {
            return EvaluateResult { type_: EvaluateResultResultType::NotRun, value: Local::<Value>::new() };
        }
        // Temporarily allow eval.
        InjectedScriptScope::allow_code_generation_from_strings(scope as *mut InjectedScriptScope);
        InjectedScriptScope::set_try_catch_verbose(scope as *mut InjectedScriptScope);
        if include_command_line_api {
            InjectedScriptScope::install_command_line_api(scope as *mut InjectedScriptScope);
        }
        let maybe_result_value: MaybeLocal<Value> = {
            rt::object!(
                microtasks_scope = MicrotasksScope::construct(
                    InjectedScriptScope::context(scope as *const InjectedScriptScope),
                    MicrotasksScopeType::RunMicrotasks
                )
            );
            let source = to_v8_string_string_view(V8InspectorImpl::isolate((*this).m_inspector), &raw const expression);
            evaluate_global(
                V8InspectorImpl::isolate((*this).m_inspector),
                source,
                EvaluateGlobalMode::Default,
                /* repl_mode= */ false,
            )
        };
        if TryCatch::has_caught(InjectedScriptScope::try_catch(scope as *const InjectedScriptScope)) {
            return EvaluateResult {
                type_: EvaluateResultResultType::Exception,
                value: EscapableHandleScope::escape::<Value>(
                    handle_scope,
                    TryCatch::exception(InjectedScriptScope::try_catch(scope as *const InjectedScriptScope)),
                ),
            };
        }
        let mut result = Local::<Value>::new();
        check!(
            MaybeLocal::<Value>::to_local(&raw const maybe_result_value, &raw mut result),
            c"maybeResultValue.ToLocal(&result)"
        );
        EvaluateResult {
            type_: EvaluateResultResultType::Success,
            value: EscapableHandleScope::escape::<Value>(handle_scope, result),
        }
    }

    pub unsafe fn stop(this: *mut Self) { V8DebuggerAgentImpl::stop((*this).m_debugger_agent.arrow()); }
}
