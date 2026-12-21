// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Console.cpp, gen/src/inspector/protocol/Console.h

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{OptionalString16, optional_2};
use crate::lib::span::span;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorU8PairMember, VectorU8PairU8, vector};
use crate::src::copies::lib::memory::make_unique_domain_dispatcher_impl;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraitsString16;
use crate::src::inspector::v8_console_agent_impl::V8ConsoleAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::encode_indefinite_length_map_start;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, UberDispatcher, WeakPtr, create_notification,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::find_by_first_with_default_value;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    AppendSerialized, ContainerSerializer, DeserializerDescriptor, DeserializerDescriptorField, DeserializerState,
    ObjectSerializer, ProtocolObject, ProtocolTypeTraits, ProtocolTypeTraitsI32, ProtocolTypeTraitsOptional,
    v8_crdtp_serialize_field,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{make_span, span_from};
use rt::{Place as _, Ptr, Text as _};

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
    pub m_line: optional_2<i32>,
    pub m_column: optional_2<i32>,
}

rt::derives!(ConsoleMessage, base: ProtocolObject<ConsoleMessage>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageBuilder<const STATE: i32> {
    pub m_result: unique_ptr<ConsoleMessage, default_delete<ConsoleMessage>>,
}

impl ConsoleMessageBuilder<14> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<ConsoleMessage, default_delete<ConsoleMessage>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl ConsoleMessageBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<ConsoleMessage>()).cast::<ConsoleMessage>();
        p.construct();
        Self { m_result: unique_ptr::with_ptr(p) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_source(&self, value: Ptr<String16>) -> Ptr<ConsoleMessageBuilder<2>> {
        self.m_result.set_source(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> ConsoleMessageBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<ConsoleMessageBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for ConsoleMessageBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConsoleMessageBuilder<0>) { ConsoleMessageBuilder::<0>::destroy(&*this) }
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
    type_info: ptr::null(),
    slots: ConsoleMessageVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl ConsoleMessage {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ConsoleMessageVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONSOLE_MESSAGE_VTABLE));
        self.m_url.destroy();
        self.m_text.destroy();
        self.m_level.destroy();
        self.m_source.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_source(&self, value: Ptr<String16>) { self.m_source.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_level(&self, value: Ptr<String16>) { self.m_level.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_text(&self, value: Ptr<String16>) { self.m_text.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_url(&self, value: Ptr<String16>) { self.m_url.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_line(&self, value: i32) { self.m().m_line = optional_2::from_value_2(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_column(&self, value: i32) { self.m().m_column = optional_2::from_value_2(value); }
}

impl ConsoleMessageBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_level(&self, value: Ptr<String16>) -> Ptr<ConsoleMessageBuilder<6>> {
        self.m_result.set_level(value);
        self.cast_state::<6>()
    }
}

impl ConsoleMessageBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_text(&self, value: Ptr<String16>) -> Ptr<ConsoleMessageBuilder<14>> {
        self.m_result.set_text(value);
        self.cast_state::<14>()
    }
}

impl ConsoleMessage {
    /// Defined below
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ProtocolObject<Self>>().m() = ProtocolObject::<Self>::new();
        self.m().vptr = Ptr::new(rt::table!(CONSOLE_MESSAGE_VTABLE));
        self.m().m_source = String16::new();
        self.m().m_level = String16::new();
        self.m().m_text = String16::new();
        self.m().m_url = OptionalString16::new();
        self.m().m_line = optional_2::<i32>::new();
        self.m().m_column = optional_2::<i32>::new();
    }
}

// ------------- Backend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend {
    pub vptr: Ptr<rt::Table>,
}

impl Backend {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(BACKEND_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
    type_info: ptr::null(),
    slots: BackendVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub frontend_channel: Ptr<FrontendChannel>,
}

impl Frontend {
    #[inline]
    pub unsafe fn new(frontend_channel: Ptr<FrontendChannel>) -> Self { Self { frontend_channel } }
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

pub static SOURCE_ENUM_XML: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"xml".as_ptr()));

pub static SOURCE_ENUM_JAVASCRIPT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"javascript".as_ptr()));

pub static SOURCE_ENUM_NETWORK: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"network".as_ptr()));

pub static CONSOLE_API: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"console-api".as_ptr()));

pub static SOURCE_ENUM_STORAGE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"storage".as_ptr()));

pub static SOURCE_ENUM_APPCACHE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"appcache".as_ptr()));

pub static SOURCE_ENUM_RENDERING: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"rendering".as_ptr()));

pub static SOURCE_ENUM_SECURITY: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"security".as_ptr()));

pub static SOURCE_ENUM_OTHER: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"other".as_ptr()));

pub static SOURCE_ENUM_DEPRECATION: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"deprecation".as_ptr()));

pub static SOURCE_ENUM_WORKER: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"worker".as_ptr()));

pub static LEVEL_ENUM_LOG: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"log".as_ptr()));

pub static LEVEL_ENUM_WARNING: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"warning".as_ptr()));

pub static LEVEL_ENUM_ERROR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"error".as_ptr()));

pub static LEVEL_ENUM_DEBUG: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"debug".as_ptr()));

pub static LEVEL_ENUM_INFO: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"info".as_ptr()));

impl ConsoleMessage {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if S_DESC_GUARD.begin() {
            S_DESC
                .start()
                .construct(DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(), rt::len(DESERIALIZER_DESCRIPTOR_FIELDS.p()));
            S_DESC_GUARD.end();
        }
        S_DESC.p()
    }
}

pub static DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 6]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"column".as_ptr()), __size: 6 },
        is_optional: true,
        deserializer: Some(ConsoleMessageDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"level".as_ptr()), __size: 5 },
        is_optional: false,
        deserializer: Some(ConsoleMessageDeserializerDescriptorClosure_2::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"line".as_ptr()), __size: 4 },
        is_optional: true,
        deserializer: Some(ConsoleMessageDeserializerDescriptorClosure_3::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"source".as_ptr()), __size: 6 },
        is_optional: false,
        deserializer: Some(ConsoleMessageDeserializerDescriptorClosure_4::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"text".as_ptr()), __size: 4 },
        is_optional: false,
        deserializer: Some(ConsoleMessageDeserializerDescriptorClosure_5::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"url".as_ptr()), __size: 3 },
        is_optional: true,
        deserializer: Some(ConsoleMessageDeserializerDescriptorClosure_6::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ConsoleMessageDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(__state, __obj.cast::<ConsoleMessage>().m_column.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ConsoleMessageDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<ConsoleMessage>().m_level.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl ConsoleMessageDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(__state, __obj.cast::<ConsoleMessage>().m_line.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl ConsoleMessageDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<ConsoleMessage>().m_source.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl ConsoleMessageDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<ConsoleMessage>().m_text.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessageDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl ConsoleMessageDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(__state, __obj.cast::<ConsoleMessage>().m_url.p())
    }
}

pub static S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ConsoleMessage {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<7>(Ptr::new(rt::literal(b"source\0"))),
            self.m_source.p(),
        );
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<6>(Ptr::new(rt::literal(b"level\0"))),
            self.m_level.p(),
        );
        v8_crdtp_serialize_field!(Ptr::new(rt::literal(b"text\0")), self.m_text.p(), serializer);
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<4>(Ptr::new(rt::literal(b"url\0"))),
            self.m_url.p(),
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsI32>(
            make_span::<5>(Ptr::new(rt::literal(b"line\0"))),
            self.m_line.p(),
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsI32>(
            make_span::<7>(Ptr::new(rt::literal(b"column\0"))),
            self.m_column.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(ConsoleMessage as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl Frontend {
    // ------------- Enum values from params.

    // ------------- Frontend notifications.

    pub unsafe fn message_added(&self, mut message: unique_ptr<ConsoleMessage, default_delete<ConsoleMessage>>) {
        let _message = rt::guard(message.p());
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field::<_, _, ProtocolTypeTraits<ConsoleMessage>>(
            make_span::<8>(Ptr::new(rt::literal(b"message\0"))),
            message,
        );
        self.frontend_channel
            .send_protocol_notification(create_notification(c"Console.messageAdded".p(), serializer.finish()));
    }

    pub unsafe fn flush(&self) { self.frontend_channel.flush_protocol_notifications(); }

    pub unsafe fn send_raw_notification(
        &self,
        mut notification: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _notification = rt::guard(notification.p());
        self.frontend_channel.send_protocol_notification(unique_ptr::new_move(notification.p()));
    }
}

// --------------------- Dispatcher.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImpl {
    pub base: DomainDispatcher,
    pub m_backend: Ptr<Backend>,
}

rt::derives!(DomainDispatcherImpl, base: DomainDispatcher);

impl DomainDispatcherImpl {
    #[inline]
    pub unsafe fn construct(&self, frontend_channel: Ptr<FrontendChannel>, backend: Ptr<Backend>) {
        DomainDispatcher::construct(self, frontend_channel);
        self.m().vptr = Ptr::new(rt::table!(DOMAIN_DISPATCHER_IMPL_VTABLE));
        self.m().m_backend = backend;
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DomainDispatcherImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { DomainDispatcher::destroy(self); }

    pub unsafe fn clear_messages_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).clear_messages(Ptr::new(p1)) }

    pub unsafe fn disable_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).disable(Ptr::new(p1)) }

    pub unsafe fn enable_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).enable(Ptr::new(p1)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImplVtable {
    pub destroy: unsafe fn(*mut DomainDispatcherImpl),
    pub delete: unsafe fn(*mut DomainDispatcherImpl),
    pub dispatch: unsafe fn(*mut DomainDispatcherImpl, span<u8>, *mut Dispatchable) -> bool,
}

pub static DOMAIN_DISPATCHER_IMPL_VTABLE: rt::Const<(rt::VTable<DomainDispatcherImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DomainDispatcherImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            dispatch: |p0, p1, p2| unsafe { (*p0).dispatch(p1, Ptr::new(p2)) },
        },
    },));

/// This helper method with a static map of command methods (instance methods
/// of DomainDispatcherImpl declared just above) by their name is used immediately below,
/// in the DomainDispatcherImpl::dispatch method.
pub unsafe fn command_by_name(command_name: span<u8>) -> rt::MemberFn {
    if COMMAND_BY_NAME_COMMANDS_GUARD.begin() {
        let commands = rt::new_at(
            rt::operator_new(size_of::<VectorU8PairMember>()).cast::<VectorU8PairMember>(),
            VectorU8PairMember::from_initializer_list_initializer_list(initializer_list::of(&[
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"clearMessages".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::clear_messages_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"disable".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::disable_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"enable".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::enable_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
            ])),
        );
        *COMMAND_BY_NAME_COMMANDS.p().m() = commands;
        COMMAND_BY_NAME_COMMANDS_GUARD.end();
    }
    find_by_first_with_default_value::<rt::MemberFn>(
        *COMMAND_BY_NAME_COMMANDS.p(),
        command_name,
        rt::zeroed!(rt::MemberFn),
    )
}

pub static COMMAND_BY_NAME_COMMANDS: rt::Global<Ptr<VectorU8PairMember>> = rt::Global::zeroed();

pub static COMMAND_BY_NAME_COMMANDS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn dispatch(&self, command_name: span<u8>, dispatchable: Ptr<Dispatchable>) -> bool {
        let handler = command_by_name(command_name);
        if handler.is_none() {
            return false;
        }
        handler.get::<unsafe fn(*mut Self, *mut Dispatchable), _>(self.p())(
            handler.adjust(self.p()).raw(),
            dispatchable.raw(),
        );
        true
    }

    pub unsafe fn clear_messages(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8ConsoleAgentImpl>().clear_messages(response);
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }

    pub unsafe fn disable(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8ConsoleAgentImpl>().disable(response);
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }

    pub unsafe fn enable(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8ConsoleAgentImpl>().enable(response);
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }
}

/// This helper method (with a static map of redirects) is used from Dispatcher::wire
/// immediately below.
pub unsafe fn sorted_redirects() -> Ptr<VectorU8PairU8> {
    if SORTED_REDIRECTS_REDIRECTS_GUARD.begin() {
        let redirects =
            rt::new_at(rt::operator_new(size_of::<VectorU8PairU8>()).cast::<VectorU8PairU8>(), VectorU8PairU8::new());
        *SORTED_REDIRECTS_REDIRECTS.p().m() = redirects;
        SORTED_REDIRECTS_REDIRECTS_GUARD.end();
    }
    *SORTED_REDIRECTS_REDIRECTS.p()
}

pub static SORTED_REDIRECTS_REDIRECTS: rt::Global<Ptr<VectorU8PairU8>> = rt::Global::zeroed();

pub static SORTED_REDIRECTS_REDIRECTS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Dispatcher {
    pub unsafe fn wire(uber: Ptr<UberDispatcher>, backend: Ptr<Backend>) {
        rt::scoped!(unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>, dispatcher = make_unique_domain_dispatcher_impl(uber.channel(), backend));
        uber.wire_backend(
            span_from(c"Console".p()),
            sorted_redirects(),
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr(dispatcher.p()),
        );
    }
}
