// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Console.cpp, gen/src/inspector/protocol/Console.h

use crate::lib::__optional::optional::optional_i32;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_577e, unique_ptr_ConsoleMessage, unique_ptr_DomainDispatcher, unique_ptr_Serializable,
};
use crate::src::copies::lib::__optional::optional::optional_String16;
use crate::src::copies::lib::__utility::pair::__Cr_pair_span_const_u8_member_5423f;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_pair_span_const_u8_member_cad76, vector_pair_span_const_u8_span_const_u8, vector_u8,
};
use crate::src::copies::lib::initializer_list::std__initializer_list_pair_span_const_u8_member_d52b5;
use crate::src::copies::lib::span::{span_const_i8, span_const_u8};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraits_String16;
use crate::src::inspector::v8_console_agent_impl::V8ConsoleAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::EncodeIndefiniteLengthMapStart;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    CreateNotification, DispatchResponse, Dispatchable, DomainDispatcher, DomainDispatcher_WeakPtr, UberDispatcher,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::v8_crdtp_FindByFirst_member_vector_pair_span_const_u8_member_ref_span_const_11d5d;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::{FrontendChannel, FrontendChannel_vtable};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    ContainerSerializer, DeserializerDescriptor, DeserializerDescriptor_Field, DeserializerState, ObjectSerializer,
    ProtocolObject_ConsoleMessage, ProtocolTypeTraits_optional_String16, ProtocolTypeTraits_optional_i32,
};
use crate::third_party::inspector_protocol::crdtp::span::{
    MakeSpan_4, MakeSpan_5, MakeSpan_6, MakeSpan_7, MakeSpan_8, SpanFrom,
};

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
            name: span_const_i8 { __data_: c"column".as_ptr(), __size_: 6 },
            is_optional: true,
            deserializer: Some(ConsoleMessage_deserializer_descriptor_Lambda_48::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"level".as_ptr(), __size_: 5 },
            is_optional: false,
            deserializer: Some(ConsoleMessage_deserializer_descriptor_Lambda_49::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"line".as_ptr(), __size_: 4 },
            is_optional: true,
            deserializer: Some(ConsoleMessage_deserializer_descriptor_Lambda_50::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"source".as_ptr(), __size_: 6 },
            is_optional: false,
            deserializer: Some(ConsoleMessage_deserializer_descriptor_Lambda_51::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"text".as_ptr(), __size_: 4 },
            is_optional: false,
            deserializer: Some(ConsoleMessage_deserializer_descriptor_Lambda_52::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"url".as_ptr(), __size_: 3 },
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
        ProtocolTypeTraits_optional_i32::Deserialize(__state, &raw mut (*(__obj as *mut ConsoleMessage)).m_column)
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
        ProtocolTypeTraits_optional_i32::Deserialize(__state, &raw mut (*(__obj as *mut ConsoleMessage)).m_line)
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
        ProtocolTypeTraits_optional_String16::Deserialize(__state, &raw mut (*(__obj as *mut ConsoleMessage)).m_url)
    }
}

pub static ConsoleMessage_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ConsoleMessage_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ConsoleMessage {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_7(c"source".as_ptr() as *const [i8; 7]),
            &raw const (*this).m_source,
        );
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_6(c"level".as_ptr() as *const [i8; 6]),
            &raw const (*this).m_level,
        );
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_5(c"text".as_ptr() as *const [i8; 5]),
            &raw const (*this).m_text,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            &raw mut serializer,
            MakeSpan_4(c"url".as_ptr() as *const [i8; 4]),
            &raw const (*this).m_url,
        );
        ContainerSerializer::AddField_i32_optional_i32_ref(
            &raw mut serializer,
            MakeSpan_5(c"line".as_ptr() as *const [i8; 5]),
            &raw const (*this).m_line,
        );
        ContainerSerializer::AddField_i32_optional_i32_ref(
            &raw mut serializer,
            MakeSpan_7(c"column".as_ptr() as *const [i8; 7]),
            &raw const (*this).m_column,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

impl Frontend {
    pub unsafe fn messageAdded(this: *mut Self, mut message: unique_ptr_ConsoleMessage) {
        let _message = rt::guard(&raw mut message);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        let mut serializer = rt::room!(ObjectSerializer);
        ObjectSerializer::ctor(&raw mut serializer);
        let _serializer = rt::guard(&raw mut serializer);
        ObjectSerializer::AddField_unique_ptr_ConsoleMessage(
            &raw mut serializer,
            MakeSpan_8(c"message".as_ptr() as *const [i8; 8]),
            message,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Console.messageAdded".as_ptr(),
                ObjectSerializer::Finish(&raw mut serializer),
            )),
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
    pub Dispatch: unsafe fn(*mut DomainDispatcherImpl, span_const_u8, *mut Dispatchable) -> bool,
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

// This helper method with a static map of command methods (instance methods
// of DomainDispatcherImpl declared just above) by their name is used immediately below,
// in the DomainDispatcherImpl::Dispatch method.
pub unsafe fn CommandByName(command_name: span_const_u8) -> rt::MemberFn {
    if CommandByName_commands_guard.begin() {
        *CommandByName_commands.p() = CommandByName_Lambda::call(&CommandByName_Lambda { _empty: 0 });
        CommandByName_commands_guard.end();
    }
    v8_crdtp_FindByFirst_member_vector_pair_span_const_u8_member_ref_span_const_11d5d(
        *CommandByName_commands.p(),
        command_name,
        rt::zeroed!(rt::MemberFn),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandByName_Lambda {
    pub _empty: u8,
}

pub static CommandByName_commands: rt::Global<*mut __Cr_vector_pair_span_const_u8_member_cad76> = rt::Global::zeroed();

pub static CommandByName_commands_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CommandByName_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut __Cr_vector_pair_span_const_u8_member_cad76 {
        let commands: *mut __Cr_vector_pair_span_const_u8_member_cad76 = {
            let mut t_2 = rt::room!(rt::MemberFn);
            let mut t_3 = rt::room!(rt::MemberFn);
            let mut t_4 = rt::room!(rt::MemberFn);
            let p_1 = rt::operator_new(size_of::<__Cr_vector_pair_span_const_u8_member_cad76>())
                as *mut __Cr_vector_pair_span_const_u8_member_cad76;
            let t_5: [__Cr_pair_span_const_u8_member_5423f; 3] = [
                __Cr_pair_span_const_u8_member_5423f::new_span_const_u8_member_0(
                    SpanFrom(c"clearMessages".as_ptr()),
                    {
                        t_2 = rt::MemberFn::new(
                            DomainDispatcherImpl::clearMessages
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_2
                    },
                ),
                __Cr_pair_span_const_u8_member_5423f::new_span_const_u8_member_0(SpanFrom(c"disable".as_ptr()), {
                    t_3 = rt::MemberFn::new(
                        DomainDispatcherImpl::disable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    );
                    &raw mut t_3
                }),
                __Cr_pair_span_const_u8_member_5423f::new_span_const_u8_member_0(SpanFrom(c"enable".as_ptr()), {
                    t_4 = rt::MemberFn::new(
                        DomainDispatcherImpl::enable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    );
                    &raw mut t_4
                }),
            ];
            __Cr_vector_pair_span_const_u8_member_cad76::ctor(
                p_1,
                std__initializer_list_pair_span_const_u8_member_d52b5 {
                    __begin_: &raw const t_5 as *const __Cr_pair_span_const_u8_member_5423f,
                    __size_: 3,
                },
            );
            p_1
        };
        commands
    }
}

impl DomainDispatcherImpl {
    pub unsafe fn Dispatch(this: *mut Self, command_name: span_const_u8, dispatchable: *mut Dispatchable) -> bool {
        let handler = CommandByName(command_name);
        if !handler.is_some() {
            return false;
        }
        handler.get::<unsafe fn(*mut Self, *mut Dispatchable), _>(this)(handler.adjust(this), dispatchable);
        true
    }

    pub unsafe fn clearMessages(this: *mut Self, dispatchable: *mut Dispatchable) {
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8ConsoleAgentImpl::clearMessages(&raw mut response, (*this).m_backend as *mut V8ConsoleAgentImpl);
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsFallThrough(&raw const response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(&raw const response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                &raw const response,
                unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            );
        }
    }

    pub unsafe fn disable(this: *mut Self, dispatchable: *mut Dispatchable) {
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8ConsoleAgentImpl::disable(&raw mut response, (*this).m_backend as *mut V8ConsoleAgentImpl);
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsFallThrough(&raw const response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(&raw const response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                &raw const response,
                unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            );
        }
    }

    pub unsafe fn enable(this: *mut Self, dispatchable: *mut Dispatchable) {
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8ConsoleAgentImpl::enable(&raw mut response, (*this).m_backend as *mut V8ConsoleAgentImpl);
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsFallThrough(&raw const response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(&raw const response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                &raw const response,
                unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            );
        }
    }
}

// This helper method (with a static map of redirects) is used from Dispatcher::wire
// immediately below.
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
        let redirects: *mut vector_pair_span_const_u8_span_const_u8 = rt::new_at(
            rt::operator_new(size_of::<vector_pair_span_const_u8_span_const_u8>())
                as *mut vector_pair_span_const_u8_span_const_u8,
            vector_pair_span_const_u8_span_const_u8::new(),
        );
        redirects
    }
}

impl Dispatcher {
    // static
    pub unsafe fn wire(uber: *mut UberDispatcher, backend: *mut Backend) {
        let mut dispatcher = make_unique_577e(UberDispatcher::channel(uber), backend);
        let _dispatcher = rt::guard(&raw mut dispatcher);
        UberDispatcher::WireBackend(
            uber,
            SpanFrom(c"Console".as_ptr()),
            SortedRedirects(),
            unique_ptr_DomainDispatcher::new_bcf5(&raw mut dispatcher),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage_vtable {
    pub AppendSerialized: unsafe fn(*const ConsoleMessage, *mut vector_u8),
    pub destroy: unsafe fn(*mut ConsoleMessage),
    pub delete: unsafe fn(*mut ConsoleMessage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage {
    pub base: ProtocolObject_ConsoleMessage,
    pub m_source: String16,
    pub m_level: String16,
    pub m_text: String16,
    pub m_url: optional_String16,
    pub m_line: optional_i32,
    pub m_column: optional_i32,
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
pub struct ConsoleMessage_ConsoleMessageBuilder_0 {
    pub m_result: unique_ptr_ConsoleMessage,
}

impl rt::Destroy for ConsoleMessage_ConsoleMessageBuilder_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConsoleMessage_ConsoleMessageBuilder_0) {
        ConsoleMessage_ConsoleMessageBuilder_0::dtor(this)
    }
}

impl ConsoleMessage_ConsoleMessageBuilder_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ConsoleMessage::dtor(&raw mut (*this).m_result); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage_ConsoleMessageBuilder_14 {
    pub m_result: unique_ptr_ConsoleMessage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage_ConsoleMessageBuilder_2 {
    pub m_result: unique_ptr_ConsoleMessage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleMessage_ConsoleMessageBuilder_6 {
    pub m_result: unique_ptr_ConsoleMessage,
}

impl ConsoleMessage_ConsoleMessageBuilder_14 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_ConsoleMessage {
        unique_ptr_ConsoleMessage::new(&raw mut (*this).m_result)
    }
}

impl ConsoleMessage_ConsoleMessageBuilder_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<ConsoleMessage>()) as *mut ConsoleMessage;
        ConsoleMessage::ctor(p_1);
        Self { m_result: unique_ptr_ConsoleMessage::new_default_delete_ConsoleMessage_0(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut ConsoleMessage_ConsoleMessageBuilder_2 {
        this as *mut ConsoleMessage_ConsoleMessageBuilder_2
    }
}

impl ConsoleMessage_ConsoleMessageBuilder_2 {
    #[inline]
    pub unsafe fn castState_4(this: *mut Self) -> *mut ConsoleMessage_ConsoleMessageBuilder_6 {
        this as *mut ConsoleMessage_ConsoleMessageBuilder_6
    }
}

impl ConsoleMessage_ConsoleMessageBuilder_6 {
    #[inline]
    pub unsafe fn castState_8(this: *mut Self) -> *mut ConsoleMessage_ConsoleMessageBuilder_14 {
        this as *mut ConsoleMessage_ConsoleMessageBuilder_14
    }
}

impl ConsoleMessage {
    #[inline]
    pub unsafe fn create() -> ConsoleMessage_ConsoleMessageBuilder_0 { ConsoleMessage_ConsoleMessageBuilder_0::new() }

    // ------------- Type and builder method definitions.
    //
    // These methods separate from the type declaration because of
    // https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    // mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ConsoleMessage_VTABLE.0.0.slots as *const rt::Table;
        optional_String16::dtor(&raw mut (*this).m_url);
        String16::dtor(&raw mut (*this).m_text);
        String16::dtor(&raw mut (*this).m_level);
        String16::dtor(&raw mut (*this).m_source);
        ProtocolObject_ConsoleMessage::dtor(this as *mut ProtocolObject_ConsoleMessage);
    }

    #[inline]
    pub unsafe fn setSource(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_source, value);
    }

    #[inline]
    pub unsafe fn setLevel(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_level, value);
    }

    #[inline]
    pub unsafe fn setText(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_text, value);
    }

    #[inline]
    pub unsafe fn setUrl(this: *mut Self, value: *const String16) {
        optional_String16::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_url, value);
    }

    #[inline]
    pub unsafe fn setLine(this: *mut Self, value: i32) {
        (*this).m_line = optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(value);
    }

    #[inline]
    pub unsafe fn setColumn(this: *mut Self, value: i32) {
        (*this).m_column = optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(value);
    }
}

impl ConsoleMessage_ConsoleMessageBuilder_0 {
    #[inline]
    pub unsafe fn setSource(this: *mut Self, value: *const String16) -> *mut ConsoleMessage_ConsoleMessageBuilder_2 {
        ConsoleMessage::setSource((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl ConsoleMessage_ConsoleMessageBuilder_2 {
    #[inline]
    pub unsafe fn setLevel(this: *mut Self, value: *const String16) -> *mut ConsoleMessage_ConsoleMessageBuilder_6 {
        ConsoleMessage::setLevel((*this).m_result.op_arrow(), value);
        Self::castState_4(this)
    }
}

impl ConsoleMessage_ConsoleMessageBuilder_6 {
    #[inline]
    pub unsafe fn setText(this: *mut Self, value: *const String16) -> *mut ConsoleMessage_ConsoleMessageBuilder_14 {
        ConsoleMessage::setText((*this).m_result.op_arrow(), value);
        Self::castState_8(this)
    }
}

impl ConsoleMessage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject_ConsoleMessage) = ProtocolObject_ConsoleMessage::new();
        (*this).base.base.vptr = &raw const ConsoleMessage_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_source);
        String16::ctor(&raw mut (*this).m_level);
        String16::ctor(&raw mut (*this).m_text);
        (*this).m_url = optional_String16::new();
        (*this).m_line = optional_i32::__Cr_new_c1160();
        (*this).m_column = optional_i32::__Cr_new_c1160();
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frontend {
    pub frontend_channel_: *mut FrontendChannel,
}

impl Frontend {
    #[inline]
    pub unsafe fn new(frontend_channel: *mut FrontendChannel) -> Self { Self { frontend_channel_: frontend_channel } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dispatcher {
    pub _empty: u8,
}
