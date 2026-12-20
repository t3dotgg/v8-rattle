// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Console.cpp, gen/src/inspector/protocol/Console.h

use crate::lib::__memory::unique_ptr::{unique_ptr_ConsoleMessage, unique_ptr_DomainDispatcher, unique_ptr_Serializable};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_String16_0};
use crate::lib::__utility::pair::pair_span_const_u8_member;
use crate::lib::__vector::vector::{
    vector_JsType, vector_pair_span_const_u8_member, vector_pair_span_const_u8_span_const_u8,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::copies::lib::__memory::unique_ptr::__Cr_make_unique_DomainDispatcherImpl_0_FrontendChannel_ptr_Backend_ptr_712_b6910;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraits_String16;
use crate::src::inspector::v8_console_agent_impl::V8ConsoleAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::EncodeIndefiniteLengthMapStart;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    CreateNotification, DispatchResponse, Dispatchable, DomainDispatcher, DomainDispatcher_WeakPtr, UberDispatcher,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::FindByFirst_T;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::{FrontendChannel, FrontendChannel_vtable};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    ContainerSerializer, DeserializerDescriptor, DeserializerDescriptor_Field, DeserializerState, ObjectSerializer,
    ProtocolObject, ProtocolTypeTraits_optional_String16, v8_crdtp_ProtocolTypeTraits_2f2eb,
};
use crate::third_party::inspector_protocol::crdtp::span::{MakeSpan, SpanFrom};

// ------------- Enum values from types.

pub static Metainfo_domainName: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"Console"));

pub static Metainfo_commandPrefix: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"Console."));

pub static Metainfo_version: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

pub static ConsoleMessage_SourceEnum_Xml: rt::Global<*const i8> = rt::Global::new(c"xml".as_ptr());

pub static ConsoleMessage_SourceEnum_Javascript: rt::Global<*const i8> = rt::Global::new(c"javascript".as_ptr());

pub static ConsoleMessage_SourceEnum_Network: rt::Global<*const i8> = rt::Global::new(c"network".as_ptr());

pub static ConsoleMessage_SourceEnum_ConsoleApi: rt::Global<*const i8> = rt::Global::new(c"console-api".as_ptr());

pub static ConsoleMessage_SourceEnum_Storage: rt::Global<*const i8> = rt::Global::new(c"storage".as_ptr());

pub static ConsoleMessage_SourceEnum_Appcache: rt::Global<*const i8> = rt::Global::new(c"appcache".as_ptr());

pub static ConsoleMessage_SourceEnum_Rendering: rt::Global<*const i8> = rt::Global::new(c"rendering".as_ptr());

pub static ConsoleMessage_SourceEnum_Security: rt::Global<*const i8> = rt::Global::new(c"security".as_ptr());

pub static ConsoleMessage_SourceEnum_Other: rt::Global<*const i8> = rt::Global::new(c"other".as_ptr());

pub static ConsoleMessage_SourceEnum_Deprecation: rt::Global<*const i8> = rt::Global::new(c"deprecation".as_ptr());

pub static ConsoleMessage_SourceEnum_Worker: rt::Global<*const i8> = rt::Global::new(c"worker".as_ptr());

pub static ConsoleMessage_LevelEnum_Log: rt::Global<*const i8> = rt::Global::new(c"log".as_ptr());

pub static ConsoleMessage_LevelEnum_Warning: rt::Global<*const i8> = rt::Global::new(c"warning".as_ptr());

pub static ConsoleMessage_LevelEnum_Error: rt::Global<*const i8> = rt::Global::new(c"error".as_ptr());

pub static ConsoleMessage_LevelEnum_Debug: rt::Global<*const i8> = rt::Global::new(c"debug".as_ptr());

pub static ConsoleMessage_LevelEnum_Info: rt::Global<*const i8> = rt::Global::new(c"info".as_ptr());

pub static ConsoleMessage_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 6]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"column".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ConsoleMessage_deserializer_descriptor_Lambda_48::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"level".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ConsoleMessage_deserializer_descriptor_Lambda_49::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"line".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ConsoleMessage_deserializer_descriptor_Lambda_50::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"source".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ConsoleMessage_deserializer_descriptor_Lambda_51::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"text".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ConsoleMessage_deserializer_descriptor_Lambda_52::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"url".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ConsoleMessage_deserializer_descriptor_Lambda_53::__invoke),
        },
    ]);

impl ConsoleMessage {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if ConsoleMessage_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                ConsoleMessage_deserializer_descriptor_s_desc.start(),
                ConsoleMessage_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 6]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            ConsoleMessage_deserializer_descriptor_s_desc_guard.end();
        }
        ConsoleMessage_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage_deserializer_descriptor_Lambda_48 {
    pub _empty: u8,
}

impl ConsoleMessage_deserializer_descriptor_Lambda_48 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<i32>>::Deserialize_optional_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut ConsoleMessage)).m_column,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage_deserializer_descriptor_Lambda_49 {
    pub _empty: u8,
}

impl ConsoleMessage_deserializer_descriptor_Lambda_49 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut ConsoleMessage)).m_level)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage_deserializer_descriptor_Lambda_50 {
    pub _empty: u8,
}

impl ConsoleMessage_deserializer_descriptor_Lambda_50 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<i32>>::Deserialize_optional_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut ConsoleMessage)).m_line,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage_deserializer_descriptor_Lambda_51 {
    pub _empty: u8,
}

impl ConsoleMessage_deserializer_descriptor_Lambda_51 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut ConsoleMessage)).m_source)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage_deserializer_descriptor_Lambda_52 {
    pub _empty: u8,
}

impl ConsoleMessage_deserializer_descriptor_Lambda_52 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut ConsoleMessage)).m_text)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage_deserializer_descriptor_Lambda_53 {
    pub _empty: u8,
}

impl ConsoleMessage_deserializer_descriptor_Lambda_53 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut ConsoleMessage)).m_url,
        )
    }
}

pub static ConsoleMessage_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ConsoleMessage_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ConsoleMessage {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<7>(c"source".as_ptr() as *const [i8; 7]),
            &raw const (*this).m_source,
        );
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<6>(c"level".as_ptr() as *const [i8; 6]),
            &raw const (*this).m_level,
        );
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<5>(c"text".as_ptr() as *const [i8; 5]),
            &raw const (*this).m_text,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<4>(c"url".as_ptr() as *const [i8; 4]),
            &raw const (*this).m_url,
        );
        ContainerSerializer::AddField_i32_optional_i32_ref(
            serializer,
            MakeSpan::<5>(c"line".as_ptr() as *const [i8; 5]),
            &raw const (*this).m_line,
        );
        ContainerSerializer::AddField_i32_optional_i32_ref(
            serializer,
            MakeSpan::<7>(c"column".as_ptr() as *const [i8; 7]),
            &raw const (*this).m_column,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

impl Frontend {
    // ------------- Enum values from params.

    // ------------- Frontend notifications.

    pub unsafe fn messageAdded(this: *mut Self, mut message: unique_ptr_ConsoleMessage) {
        let _message = rt::guard(&raw mut message);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_unique_ptr_ConsoleMessage(
            serializer,
            MakeSpan::<8>(c"message".as_ptr() as *const [i8; 8]),
            message,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(c"Console.messageAdded".as_ptr(), ObjectSerializer::Finish(serializer))),
        );
    }

    pub unsafe fn flush(this: *mut Self) {
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).FlushProtocolNotifications)(
            (*this).frontend_channel_,
        );
    }

    pub unsafe fn sendRawNotification(this: *mut Self, mut notification: unique_ptr_Serializable) {
        let _notification = rt::guard(&raw mut notification);
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(unique_ptr_Serializable::new(&raw mut notification)),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImpl_vtable {
    pub destroy: unsafe fn(*mut DomainDispatcherImpl),
    pub delete: unsafe fn(*mut DomainDispatcherImpl),
    pub Dispatch: unsafe fn(*mut DomainDispatcherImpl, __Cr_span_af3c9<u8, *const u8>, *mut Dispatchable) -> bool,
}

pub static DomainDispatcherImpl_VTABLE: rt::Const<(rt::VTable<DomainDispatcherImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DomainDispatcherImpl_vtable {
            destroy: DomainDispatcherImpl::dtor,
            delete: |p0| unsafe {
                DomainDispatcherImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Dispatch: DomainDispatcherImpl::Dispatch,
        },
    },));

impl DomainDispatcherImpl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, frontendChannel: *mut FrontendChannel, backend: *mut Backend) {
        DomainDispatcher::ctor(this as *mut DomainDispatcher, frontendChannel);
        (*this).base.vptr = &raw const DomainDispatcherImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_backend = backend;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DomainDispatcher::dtor(this as *mut DomainDispatcher); }
}

/// This helper method with a static map of command methods (instance methods
/// of DomainDispatcherImpl declared just above) by their name is used immediately below,
/// in the DomainDispatcherImpl::Dispatch method.
pub unsafe fn CommandByName(command_name: __Cr_span_af3c9<u8, *const u8>) -> rt::MemberFn {
    if CommandByName_commands_guard.begin() {
        *CommandByName_commands.p() = CommandByName_Lambda::call(&CommandByName_Lambda { _empty: 0 });
        CommandByName_commands_guard.end();
    }
    FindByFirst_T::<rt::MemberFn>(*CommandByName_commands.p(), command_name, rt::zeroed!(rt::MemberFn))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandByName_Lambda {
    pub _empty: u8,
}

pub static CommandByName_commands: rt::Global<*mut vector_pair_span_const_u8_member> = rt::Global::zeroed();

pub static CommandByName_commands_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CommandByName_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut vector_pair_span_const_u8_member {
        let commands =
            rt::operator_new(size_of::<vector_pair_span_const_u8_member>()) as *mut vector_pair_span_const_u8_member;
        vector_pair_span_const_u8_member::__Cr_ctor_T_05a4d(
            commands,
            initializer_list::<pair_span_const_u8_member> {
                __begin_: &[
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"clearMessages".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::clearMessages
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"disable".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::disable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"enable".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::enable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                ] as *const [pair_span_const_u8_member; 3]
                    as *const pair_span_const_u8_member,
                __size_: 3,
            },
        );
        commands
    }
}

impl DomainDispatcherImpl {
    pub unsafe fn Dispatch(
        this: *mut Self,
        command_name: __Cr_span_af3c9<u8, *const u8>,
        dispatchable: *mut Dispatchable,
    ) -> bool {
        let handler = CommandByName(command_name);
        if !handler.is_some() {
            return false;
        }
        handler.get::<unsafe fn(*mut Self, *mut Dispatchable), _>(this)(handler.adjust(this), dispatchable);
        true
    }

    pub unsafe fn clearMessages(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8ConsoleAgentImpl::clearMessages(response, (*this).m_backend as *mut V8ConsoleAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::IsFallThrough(response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                response,
                unique_ptr_Serializable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn disable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8ConsoleAgentImpl::disable(response, (*this).m_backend as *mut V8ConsoleAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::IsFallThrough(response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                response,
                unique_ptr_Serializable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn enable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8ConsoleAgentImpl::enable(response, (*this).m_backend as *mut V8ConsoleAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::IsFallThrough(response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                response,
                unique_ptr_Serializable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }
}

/// This helper method (with a static map of redirects) is used from Dispatcher::wire
/// immediately below.
pub unsafe fn SortedRedirects() -> *const vector_pair_span_const_u8_span_const_u8 {
    if SortedRedirects_redirects_guard.begin() {
        *SortedRedirects_redirects.p() = SortedRedirects_Lambda::call(&SortedRedirects_Lambda { _empty: 0 });
        SortedRedirects_redirects_guard.end();
    }
    *SortedRedirects_redirects.p()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SortedRedirects_Lambda {
    pub _empty: u8,
}

pub static SortedRedirects_redirects: rt::Global<*mut vector_pair_span_const_u8_span_const_u8> = rt::Global::zeroed();

pub static SortedRedirects_redirects_guard: rt::StaticGuard = rt::StaticGuard::new();

impl SortedRedirects_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut vector_pair_span_const_u8_span_const_u8 {
        let redirects = rt::new_at(
            rt::operator_new(size_of::<vector_pair_span_const_u8_span_const_u8>())
                as *mut vector_pair_span_const_u8_span_const_u8,
            vector_pair_span_const_u8_span_const_u8::new(),
        );
        redirects
    }
}

impl Dispatcher {
    pub unsafe fn wire(uber: *mut UberDispatcher, backend: *mut Backend) {
        let mut dispatcher = __Cr_make_unique_DomainDispatcherImpl_0_FrontendChannel_ptr_Backend_ptr_712_b6910(
            UberDispatcher::channel(uber),
            backend,
        );
        let _dispatcher = rt::guard(&raw mut dispatcher);
        UberDispatcher::WireBackend(
            uber,
            SpanFrom(c"Console".as_ptr()),
            SortedRedirects(),
            unique_ptr_DomainDispatcher::__Cr_new_T_192_5224d::<DomainDispatcherImpl>(&raw mut dispatcher),
        );
    }
}

// ------------- Forward and enum declarations.

// ------------- Type and builder declarations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage_vtable {
    pub AppendSerialized: unsafe fn(*const ConsoleMessage, *mut vector_JsType),
    pub destroy: unsafe fn(*mut ConsoleMessage),
    pub delete: unsafe fn(*mut ConsoleMessage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage {
    pub base: ProtocolObject<ConsoleMessage>,
    pub m_source: String16,
    pub m_level: String16,
    pub m_text: String16,
    pub m_url: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_line: __Cr_optional_15d95<i32>,
    pub m_column: __Cr_optional_15d95<i32>,
}

pub static ConsoleMessage_VTABLE: rt::Const<(rt::VTable<ConsoleMessage_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConsoleMessage_vtable {
        AppendSerialized: ConsoleMessage::AppendSerialized,
        destroy: ConsoleMessage::dtor,
        delete: |p0| unsafe {
            ConsoleMessage::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage_ConsoleMessageBuilder<const STATE: i32> {
    pub m_result: unique_ptr_ConsoleMessage,
}

impl rt::Destroy for ConsoleMessage_ConsoleMessageBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConsoleMessage_ConsoleMessageBuilder<0>) {
        ConsoleMessage_ConsoleMessageBuilder::<0>::dtor(this)
    }
}

impl ConsoleMessage_ConsoleMessageBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ConsoleMessage::__Cr_dtor_16c9a(&raw mut (*this).m_result); }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<ConsoleMessage>()) as *mut ConsoleMessage;
        ConsoleMessage::ctor(p_1);
        Self { m_result: unique_ptr_ConsoleMessage::new_165(p_1) }
    }

    /// Defined below
    #[inline]
    pub unsafe fn setSource(this: *mut Self, value: *const String16) -> *mut ConsoleMessage_ConsoleMessageBuilder<2> {
        ConsoleMessage::setSource((*this).m_result.op_arrow(), value);
        Self::castState::<2>(this)
    }
}

impl ConsoleMessage_ConsoleMessageBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_ConsoleMessage {
        unique_ptr_ConsoleMessage::new(&raw mut (*this).m_result)
    }
}

impl<const STATE: i32> ConsoleMessage_ConsoleMessageBuilder<STATE> {
    #[inline]
    pub unsafe fn castState<const N: i32>(this: *mut Self) -> *mut ConsoleMessage_ConsoleMessageBuilder<N> {
        this as *mut ConsoleMessage_ConsoleMessageBuilder<N>
    }
}

impl ConsoleMessage {
    #[inline]
    pub unsafe fn create() -> ConsoleMessage_ConsoleMessageBuilder<0> {
        ConsoleMessage_ConsoleMessageBuilder::<0>::new()
    }

    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ConsoleMessage_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).m_url);
        String16::dtor(&raw mut (*this).m_text);
        String16::dtor(&raw mut (*this).m_level);
        String16::dtor(&raw mut (*this).m_source);
        ProtocolObject::<Self>::v8_crdtp_dtor_4bfa3(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setSource(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_source, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setLevel(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_level, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setText(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_text, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setUrl(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_url, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setLine(this: *mut Self, value: i32) {
        (*this).m_line = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setColumn(this: *mut Self, value: i32) {
        (*this).m_column = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(value);
    }
}

impl ConsoleMessage_ConsoleMessageBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn setLevel(this: *mut Self, value: *const String16) -> *mut ConsoleMessage_ConsoleMessageBuilder<6> {
        ConsoleMessage::setLevel((*this).m_result.op_arrow(), value);
        Self::castState::<6>(this)
    }
}

impl ConsoleMessage_ConsoleMessageBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn setText(this: *mut Self, value: *const String16) -> *mut ConsoleMessage_ConsoleMessageBuilder<14> {
        ConsoleMessage::setText((*this).m_result.op_arrow(), value);
        Self::castState::<14>(this)
    }
}

impl ConsoleMessage {
    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_dd6cf();
        (*this).base.base.vptr = &raw const ConsoleMessage_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_source);
        String16::ctor(&raw mut (*this).m_level);
        String16::ctor(&raw mut (*this).m_text);
        (*this).m_url = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).m_line = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        (*this).m_column = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
    }
}

// ------------- Backend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_vtable {
    pub destroy: unsafe fn(*mut Backend),
    pub delete: unsafe fn(*mut Backend),
    pub clearMessages: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub enable: unsafe fn(*mut DispatchResponse, *mut Backend),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend {
    pub vptr: *const rt::Table,
}

pub static Backend_VTABLE: rt::Const<(rt::VTable<Backend_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Backend_vtable {
        destroy: Backend::dtor,
        delete: |p0| unsafe {
            Backend::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        clearMessages: |p0, p1| rt::pure_virtual(),
        disable: |p0, p1| rt::pure_virtual(),
        enable: |p0, p1| rt::pure_virtual(),
    },
},));

impl Backend {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Backend_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

// ------------- Frontend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frontend {
    pub frontend_channel_: *mut FrontendChannel,
}

impl Frontend {
    #[inline]
    pub unsafe fn new(frontend_channel: *mut FrontendChannel) -> Self { Self { frontend_channel_: frontend_channel } }
}

// ------------- Dispatcher.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dispatcher {
    pub _empty: u8,
}
