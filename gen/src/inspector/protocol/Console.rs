// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Console.cpp, gen/src/inspector/protocol/Console.h

use crate::lib::initializer_list::InitializerListU8;
use crate::lib::memory::{
    ConstructWithFrontendChannel, Delete, allocator, default_delete, make_unique_frontend_channel, unique_ptr,
};
use crate::lib::optional::{OptionalString16, optional};
use crate::lib::span::span;
use crate::lib::utility::{PairU8SpanU8, pair};
use crate::lib::vector::{VectorU8Pair, vector};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraitsString16;
use crate::src::inspector::v8_console_agent_impl::V8ConsoleAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::encode_indefinite_length_map_start;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, UberDispatcher, WeakPtr, create_notification,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::find_by_first_with_default_value_member;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    AppendSerialized, ContainerSerializer, DeserializerDescriptor, DeserializerDescriptorField, DeserializerState,
    ObjectSerializer, ProtocolObject, ProtocolTypeTraits, ProtocolTypeTraitsI32, ProtocolTypeTraitsOptional,
    v8_crdtp_serialize_field,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{make_span, span_from};

// ------------- Forward and enum declarations.

// ------------- Type and builder declarations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage {
    pub base: ProtocolObject<ConsoleMessage>,
    pub m_source: String16,
    pub m_level: String16,
    pub m_text: String16,
    pub m_url: OptionalString16,
    pub m_line: optional<i32>,
    pub m_column: optional<i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageBuilder<const STATE: i32> {
    pub m_result: unique_ptr<ConsoleMessage, default_delete<ConsoleMessage>>,
}

impl ConsoleMessageBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<ConsoleMessage, default_delete<ConsoleMessage>> {
        unique_ptr::<ConsoleMessage, default_delete<ConsoleMessage>>::new_move(&raw mut (*this).m_result)
    }
}

impl ConsoleMessageBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<ConsoleMessage>()) as *mut ConsoleMessage;
        ConsoleMessage::construct(p);
        Self { m_result: unique_ptr::<ConsoleMessage, default_delete<ConsoleMessage>>::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ConsoleMessage, default_delete<ConsoleMessage>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_source(this: *mut Self, value: *const String16) -> *mut ConsoleMessageBuilder<2> {
        ConsoleMessage::set_source((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> ConsoleMessageBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut ConsoleMessageBuilder<N> {
        this as *mut ConsoleMessageBuilder<N>
    }
}

impl rt::Destroy for ConsoleMessageBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConsoleMessageBuilder<0>) { ConsoleMessageBuilder::<0>::destroy(this) }
}

impl ConsoleMessage {
    #[inline]
    pub unsafe fn create() -> ConsoleMessageBuilder<0> { ConsoleMessageBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageVtable {
    pub append_serialized: unsafe fn(*const ConsoleMessage, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut ConsoleMessage),
    pub delete: unsafe fn(*mut ConsoleMessage),
}

pub static CONSOLE_MESSAGE_VTABLE: rt::Const<(rt::VTable<ConsoleMessageVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConsoleMessageVtable {
        append_serialized: ConsoleMessage::append_serialized,
        destroy: ConsoleMessage::destroy,
        delete: |p0| unsafe {
            ConsoleMessage::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ConsoleMessage {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ConsoleMessageVtable)).delete)(this) }

    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(CONSOLE_MESSAGE_VTABLE);
        OptionalString16::destroy(&raw mut (*this).m_url);
        String16::destroy(&raw mut (*this).m_text);
        String16::destroy(&raw mut (*this).m_level);
        String16::destroy(&raw mut (*this).m_source);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(ConsoleMessage as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ConsoleMessage {
    /// Defined below
    #[inline]
    pub unsafe fn set_source(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_source, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_level(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_level, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_text(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_text, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_url(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_url, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_line(this: *mut Self, value: i32) { (*this).m_line = optional::<i32>::from_v_ref(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_column(this: *mut Self, value: i32) { (*this).m_column = optional::<i32>::from_v_ref(value); }
}

impl ConsoleMessageBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_level(this: *mut Self, value: *const String16) -> *mut ConsoleMessageBuilder<6> {
        ConsoleMessage::set_level((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl ConsoleMessageBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_text(this: *mut Self, value: *const String16) -> *mut ConsoleMessageBuilder<14> {
        ConsoleMessage::set_text((*this).m_result.arrow(), value);
        Self::cast_state::<14>(this)
    }
}

impl ConsoleMessage {
    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = rt::table!(CONSOLE_MESSAGE_VTABLE);
        (*this).m_source = String16::new();
        (*this).m_level = String16::new();
        (*this).m_text = String16::new();
        (*this).m_url = OptionalString16::new();
        (*this).m_line = optional::<i32>::new_2();
        (*this).m_column = optional::<i32>::new_2();
    }
}

// ------------- Backend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend {
    pub vptr: *const rt::Table,
}

impl Backend {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(BACKEND_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackendVtable {
    pub destroy: unsafe fn(*mut Backend),
    pub delete: unsafe fn(*mut Backend),
    pub clear_messages: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub enable: unsafe fn(*mut DispatchResponse, *mut Backend),
}

pub static BACKEND_VTABLE: rt::Const<(rt::VTable<BackendVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackendVtable {
        destroy: Backend::destroy,
        delete: |p0| unsafe {
            Backend::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clear_messages: |p0, p1| rt::pure_virtual(),
        disable: |p0, p1| rt::pure_virtual(),
        enable: |p0, p1| rt::pure_virtual(),
    },
},));

// ------------- Frontend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frontend {
    pub frontend_channel: *mut FrontendChannel,
}

impl Frontend {
    #[inline]
    pub unsafe fn new(frontend_channel: *mut FrontendChannel) -> Self { Self { frontend_channel } }
}

// ------------- Dispatcher.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dispatcher {
    pub _empty: u8,
}

// ------------- Enum values from types.

pub static DOMAIN_NAME: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"Console"));

pub static COMMAND_PREFIX: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"Console."));

pub static METAINFO_VERSION: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

pub static SOURCE_ENUM_XML: rt::Global<*const i8> = rt::Global::new(c"xml".as_ptr());

pub static SOURCE_ENUM_JAVASCRIPT: rt::Global<*const i8> = rt::Global::new(c"javascript".as_ptr());

pub static SOURCE_ENUM_NETWORK: rt::Global<*const i8> = rt::Global::new(c"network".as_ptr());

pub static CONSOLE_API: rt::Global<*const i8> = rt::Global::new(c"console-api".as_ptr());

pub static SOURCE_ENUM_STORAGE: rt::Global<*const i8> = rt::Global::new(c"storage".as_ptr());

pub static SOURCE_ENUM_APPCACHE: rt::Global<*const i8> = rt::Global::new(c"appcache".as_ptr());

pub static SOURCE_ENUM_RENDERING: rt::Global<*const i8> = rt::Global::new(c"rendering".as_ptr());

pub static SOURCE_ENUM_SECURITY: rt::Global<*const i8> = rt::Global::new(c"security".as_ptr());

pub static SOURCE_ENUM_OTHER: rt::Global<*const i8> = rt::Global::new(c"other".as_ptr());

pub static SOURCE_ENUM_DEPRECATION: rt::Global<*const i8> = rt::Global::new(c"deprecation".as_ptr());

pub static SOURCE_ENUM_WORKER: rt::Global<*const i8> = rt::Global::new(c"worker".as_ptr());

pub static LEVEL_ENUM_LOG: rt::Global<*const i8> = rt::Global::new(c"log".as_ptr());

pub static LEVEL_ENUM_WARNING: rt::Global<*const i8> = rt::Global::new(c"warning".as_ptr());

pub static LEVEL_ENUM_ERROR: rt::Global<*const i8> = rt::Global::new(c"error".as_ptr());

pub static LEVEL_ENUM_DEBUG: rt::Global<*const i8> = rt::Global::new(c"debug".as_ptr());

pub static LEVEL_ENUM_INFO: rt::Global<*const i8> = rt::Global::new(c"info".as_ptr());

impl ConsoleMessage {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                S_DESC.start(),
                DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            S_DESC_GUARD.end();
        }
        S_DESC.p()
    }
}

pub static DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 6]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"column".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(ConsoleMessageDeserializerDescriptorClosure_4::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"level".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(ConsoleMessageDeserializerDescriptorClosure::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"line".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(ConsoleMessageDeserializerDescriptorClosure_5::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"source".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(ConsoleMessageDeserializerDescriptorClosure_2::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"text".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(ConsoleMessageDeserializerDescriptorClosure_3::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"url".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(ConsoleMessageDeserializerDescriptorClosure_6::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl ConsoleMessageDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ConsoleMessage)).m_column,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ConsoleMessageDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut ConsoleMessage)).m_level)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl ConsoleMessageDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ConsoleMessage)).m_line,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ConsoleMessageDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut ConsoleMessage)).m_source)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl ConsoleMessageDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut ConsoleMessage)).m_text)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl ConsoleMessageDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ConsoleMessage)).m_url,
        )
    }
}

pub static S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ConsoleMessage {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<7>(rt::literal(b"source\0")),
            &raw const (*this).m_source,
        );
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<6>(rt::literal(b"level\0")),
            &raw const (*this).m_level,
        );
        v8_crdtp_serialize_field!(rt::literal(b"text\0"), &raw const (*this).m_text, serializer);
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<4>(rt::literal(b"url\0")),
            &raw const (*this).m_url,
        );
        ContainerSerializer::add_field_optional_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<5>(rt::literal(b"line\0")),
            &raw const (*this).m_line,
        );
        ContainerSerializer::add_field_optional_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<7>(rt::literal(b"column\0")),
            &raw const (*this).m_column,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

rt::forward!(ConsoleMessage as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl Frontend {
    // ------------- Enum values from params.

    // ------------- Frontend notifications.

    pub unsafe fn message_added(
        this: *mut Self,
        mut message: unique_ptr<ConsoleMessage, default_delete<ConsoleMessage>>,
    ) {
        let _message = rt::guard(&raw mut message);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            unique_ptr<ConsoleMessage, default_delete<ConsoleMessage>>,
            ConsoleMessage,
            ProtocolTypeTraits<ConsoleMessage>,
        >(serializer, make_span::<8>(rt::literal(b"message\0")), message);
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"Console.messageAdded".as_ptr(), ObjectSerializer::finish(serializer)),
        );
    }

    pub unsafe fn flush(this: *mut Self) { FrontendChannel::flush_protocol_notifications((*this).frontend_channel); }

    pub unsafe fn send_raw_notification(
        this: *mut Self,
        mut notification: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _notification = rt::guard(&raw mut notification);
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut notification),
        );
    }
}

// --------------------- Dispatcher.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImpl {
    pub base: DomainDispatcher,
    pub m_backend: *mut Backend,
}

impl DomainDispatcherImpl {
    #[inline]
    pub unsafe fn construct(this: *mut Self, frontend_channel: *mut FrontendChannel, backend: *mut Backend) {
        DomainDispatcher::construct(this as *mut DomainDispatcher, frontend_channel);
        (*this).base.vptr = rt::table!(DOMAIN_DISPATCHER_IMPL_VTABLE);
        (*this).m_backend = backend;
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DomainDispatcherImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DomainDispatcher::destroy(this as *mut DomainDispatcher); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImplVtable {
    pub destroy: unsafe fn(*mut DomainDispatcherImpl),
    pub delete: unsafe fn(*mut DomainDispatcherImpl),
    pub dispatch: unsafe fn(*mut DomainDispatcherImpl, span<u8, *const u8>, *mut Dispatchable) -> bool,
}

pub static DOMAIN_DISPATCHER_IMPL_VTABLE: rt::Const<(rt::VTable<DomainDispatcherImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DomainDispatcherImplVtable {
            destroy: DomainDispatcherImpl::destroy,
            delete: |p0| unsafe {
                DomainDispatcherImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            dispatch: DomainDispatcherImpl::dispatch,
        },
    },));

rt::forward!(DomainDispatcherImpl as ConstructWithFrontendChannel<Backend>: construct(this: *mut Self, frontend_channel: *mut FrontendChannel, backend: *mut Backend) = Self::construct);
rt::forward!(DomainDispatcherImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// This helper method with a static map of command methods (instance methods
/// of DomainDispatcherImpl declared just above) by their name is used immediately below,
/// in the DomainDispatcherImpl::dispatch method.
pub unsafe fn command_by_name(command_name: span<u8, *const u8>) -> rt::MemberFn {
    if COMMAND_BY_NAME_COMMANDS_GUARD.begin() {
        let commands = rt::new_at(
            rt::operator_new(size_of::<VectorU8Pair>()) as *mut VectorU8Pair,
            VectorU8Pair::from_initializer_list_initializer_list_5(InitializerListU8::of(&[
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"clearMessages".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::clear_messages as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"disable".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::disable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"enable".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::enable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
            ])),
        );
        *COMMAND_BY_NAME_COMMANDS.p() = commands;
        COMMAND_BY_NAME_COMMANDS_GUARD.end();
    }
    find_by_first_with_default_value_member(*COMMAND_BY_NAME_COMMANDS.p(), command_name, rt::zeroed!(rt::MemberFn))
}

pub static COMMAND_BY_NAME_COMMANDS: rt::Global<*mut VectorU8Pair> = rt::Global::zeroed();

pub static COMMAND_BY_NAME_COMMANDS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn dispatch(
        this: *mut Self,
        command_name: span<u8, *const u8>,
        dispatchable: *mut Dispatchable,
    ) -> bool {
        let handler = command_by_name(command_name);
        if handler.is_none() {
            return false;
        }
        handler.get::<unsafe fn(*mut Self, *mut Dispatchable), _>(this)(handler.adjust(this), dispatchable);
        true
    }

    pub unsafe fn clear_messages(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8ConsoleAgentImpl::clear_messages(response, (*this).m_backend as *mut V8ConsoleAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }

    pub unsafe fn disable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8ConsoleAgentImpl::disable(response, (*this).m_backend as *mut V8ConsoleAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }

    pub unsafe fn enable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8ConsoleAgentImpl::enable(response, (*this).m_backend as *mut V8ConsoleAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

/// This helper method (with a static map of redirects) is used from Dispatcher::wire
/// immediately below.
pub unsafe fn sorted_redirects() -> *const vector<PairU8SpanU8, allocator<PairU8SpanU8>> {
    if SORTED_REDIRECTS_REDIRECTS_GUARD.begin() {
        let redirects = rt::new_at(
            rt::operator_new(size_of::<vector<PairU8SpanU8, allocator<PairU8SpanU8>>>())
                as *mut vector<PairU8SpanU8, allocator<PairU8SpanU8>>,
            vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::new(),
        );
        *SORTED_REDIRECTS_REDIRECTS.p() = redirects;
        SORTED_REDIRECTS_REDIRECTS_GUARD.end();
    }
    *SORTED_REDIRECTS_REDIRECTS.p()
}

pub static SORTED_REDIRECTS_REDIRECTS: rt::Global<*mut vector<PairU8SpanU8, allocator<PairU8SpanU8>>> =
    rt::Global::zeroed();

pub static SORTED_REDIRECTS_REDIRECTS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Dispatcher {
    pub unsafe fn wire(uber: *mut UberDispatcher, backend: *mut Backend) {
        rt::scoped!(unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>, dispatcher = make_unique_frontend_channel::<Backend, DomainDispatcherImpl>(UberDispatcher::channel(uber), backend));
        UberDispatcher::wire_backend(
            uber,
            span_from(c"Console".as_ptr()),
            sorted_redirects(),
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr::<
                unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>,
                DomainDispatcherImpl,
            >(&raw mut dispatcher),
        );
    }
}
