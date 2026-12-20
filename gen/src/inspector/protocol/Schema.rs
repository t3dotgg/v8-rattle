// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Schema.cpp, gen/src/inspector/protocol/Schema.h

use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Domain_886c1, __Cr_unique_ptr_Domain_c2cac, make_unique_96b5, unique_ptr_DomainDispatcher,
    unique_ptr_Serializable, unique_ptr_vector_unique_ptr_Domain,
};
use crate::src::copies::lib::__utility::pair::__Cr_pair_span_const_u8_member_022b3;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_pair_span_const_u8_member_239e3, vector_pair_span_const_u8_span_const_u8, vector_u8,
};
use crate::src::copies::lib::initializer_list::std__initializer_list_pair_span_const_u8_member_fb88b;
use crate::src::copies::lib::span::{span_const_i8, span_const_u8};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraits_String16;
use crate::src::inspector::v8_schema_agent_impl::V8SchemaAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::EncodeIndefiniteLengthMapStart;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, DomainDispatcher_WeakPtr, UberDispatcher,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::v8_crdtp_FindByFirst_member_vector_pair_span_const_u8_member_ref_span_const_fde72;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::{FrontendChannel, FrontendChannel_vtable};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    ContainerSerializer, DeserializableProtocolObject_Domain, DeserializerDescriptor, DeserializerDescriptor_Field,
    DeserializerState, ObjectSerializer, ProtocolObject_Domain,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{MakeSpan_5, MakeSpan_8, SpanFrom};

pub static Metainfo_domainName: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"Schema"));

pub static Metainfo_commandPrefix: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"Schema."));

pub static Metainfo_version: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

pub static Domain_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> = rt::Const::new([
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"name".as_ptr(), __size_: 4 },
        is_optional: false,
        deserializer: Some(Domain_deserializer_descriptor_Lambda_30::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"version".as_ptr(), __size_: 7 },
        is_optional: false,
        deserializer: Some(Domain_deserializer_descriptor_Lambda_31::__invoke),
    },
]);

impl Domain {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if Domain_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                Domain_deserializer_descriptor_s_desc.start(),
                Domain_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            Domain_deserializer_descriptor_s_desc_guard.end();
        }
        Domain_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_deserializer_descriptor_Lambda_30 {
    pub _empty: u8,
}

impl Domain_deserializer_descriptor_Lambda_30 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut Domain)).m_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_deserializer_descriptor_Lambda_31 {
    pub _empty: u8,
}

impl Domain_deserializer_descriptor_Lambda_31 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut Domain)).m_version)
    }
}

pub static Domain_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static Domain_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl Domain {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_5(c"name".as_ptr() as *const [i8; 5]),
            &raw const (*this).m_name,
        );
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_8(c"version".as_ptr() as *const [i8; 8]),
            &raw const (*this).m_version,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

impl crate::gen_::include::inspector::Schema::Domain {
    // static
    pub unsafe fn fromBinary(data: *const u8, length: usize) -> __Cr_unique_ptr_Domain_c2cac {
        __Cr_unique_ptr_Domain_c2cac::new_Domain_e1be(
            &mut rt::scoped(DeserializableProtocolObject_Domain::FromBinary(data, length)).0,
        )
    }
}

impl Frontend {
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
    v8_crdtp_FindByFirst_member_vector_pair_span_const_u8_member_ref_span_const_fde72(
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

pub static CommandByName_commands: rt::Global<*mut __Cr_vector_pair_span_const_u8_member_239e3> = rt::Global::zeroed();

pub static CommandByName_commands_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CommandByName_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut __Cr_vector_pair_span_const_u8_member_239e3 {
        let commands: *mut __Cr_vector_pair_span_const_u8_member_239e3 = {
            let mut t_2 = rt::room!(rt::MemberFn);
            let p_1 = rt::operator_new(size_of::<__Cr_vector_pair_span_const_u8_member_239e3>())
                as *mut __Cr_vector_pair_span_const_u8_member_239e3;
            let t_3: [__Cr_pair_span_const_u8_member_022b3; 1] =
                [__Cr_pair_span_const_u8_member_022b3::new_span_const_u8_member_0(SpanFrom(c"getDomains".as_ptr()), {
                    t_2 = rt::MemberFn::new(
                        DomainDispatcherImpl::getDomains as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    );
                    &raw mut t_2
                })];
            __Cr_vector_pair_span_const_u8_member_239e3::ctor(
                p_1,
                std__initializer_list_pair_span_const_u8_member_fb88b {
                    __begin_: &raw const t_3 as *const __Cr_pair_span_const_u8_member_022b3,
                    __size_: 1,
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

    pub unsafe fn getDomains(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        let mut out_domains = unique_ptr_vector_unique_ptr_Domain::new_8fe0();
        let _out_domains = rt::guard(&raw mut out_domains);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8SchemaAgentImpl::getDomains(
            &raw mut response,
            (*this).m_backend as *mut V8SchemaAgentImpl,
            &raw mut out_domains,
        );
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsFallThrough(&raw const response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(&raw const response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            let mut result = unique_ptr_Serializable::new_default_delete_Serializable_0();
            let _result = rt::guard(&raw mut result);
            if DispatchResponse::IsSuccess(&raw const response) {
                let mut serializer = rt::room!(ObjectSerializer);
                ObjectSerializer::ctor(&raw mut serializer);
                let _serializer = rt::guard(&raw mut serializer);
                ObjectSerializer::AddField_2776(
                    &raw mut serializer,
                    MakeSpan_8(c"domains".as_ptr() as *const [i8; 8]),
                    out_domains,
                );
                unique_ptr_Serializable::op_assign(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::Finish(&raw mut serializer)).0,
                );
            } else {
                unique_ptr_Serializable::op_assign(
                    &raw mut result,
                    &mut rt::scoped(Serializable::From(&mut rt::scoped(vector_u8::new()).0)).0,
                );
            }
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                &raw const response,
                unique_ptr_Serializable::new(&raw mut result),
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
        let mut dispatcher = make_unique_96b5(UberDispatcher::channel(uber), backend);
        let _dispatcher = rt::guard(&raw mut dispatcher);
        UberDispatcher::WireBackend(
            uber,
            SpanFrom(c"Schema".as_ptr()),
            SortedRedirects(),
            unique_ptr_DomainDispatcher::new_38b6(&raw mut dispatcher),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_vtable {
    pub AppendSerialized: unsafe fn(*const Domain, *mut vector_u8),
    pub destroy: unsafe fn(*mut Domain),
    pub delete: unsafe fn(*mut Domain),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain {
    pub base_ProtocolObject_Domain: ProtocolObject_Domain,
    pub base_Domain: crate::gen_::include::inspector::Schema::Domain,
    pub m_name: String16,
    pub m_version: String16,
}

pub static Domain_VTABLE: rt::Const<(
    rt::VTable<Domain_vtable>,
    rt::VTable<crate::gen_::include::inspector::Schema::Domain_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Domain_vtable {
            AppendSerialized: Domain::AppendSerialized,
            destroy: Domain::dtor,
            delete: |p0| unsafe {
                Domain::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -8,
        type_info: std::ptr::null(),
        slots: crate::gen_::include::inspector::Schema::Domain_vtable {
            AppendSerialized: |p0, p1| unsafe {
                Domain::AppendSerialized((p0 as *const u8).sub(8) as *const Domain, p1)
            },
            destroy: |p0| unsafe { Domain::dtor((p0 as *mut u8).sub(8) as *mut Domain) },
            delete: |p0| unsafe {
                Domain::dtor((p0 as *mut u8).sub(8) as *mut Domain);
                rt::operator_delete((p0 as *mut u8).sub(8) as *mut rt::c_void);
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_DomainBuilder_0 {
    pub m_result: __Cr_unique_ptr_Domain_886c1,
}

impl rt::Destroy for Domain_DomainBuilder_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_DomainBuilder_0) { Domain_DomainBuilder_0::dtor(this) }
}

impl Domain_DomainBuilder_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_Domain_886c1::dtor(&raw mut (*this).m_result); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_DomainBuilder_2 {
    pub m_result: __Cr_unique_ptr_Domain_886c1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_DomainBuilder_6 {
    pub m_result: __Cr_unique_ptr_Domain_886c1,
}

impl Domain_DomainBuilder_6 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> __Cr_unique_ptr_Domain_886c1 {
        __Cr_unique_ptr_Domain_886c1::new(&raw mut (*this).m_result)
    }
}

impl Domain_DomainBuilder_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<Domain>()) as *mut Domain;
        Domain::ctor(p_1);
        Self { m_result: __Cr_unique_ptr_Domain_886c1::new_default_delete_Domain_0(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut Domain_DomainBuilder_2 { this as *mut Domain_DomainBuilder_2 }
}

impl Domain_DomainBuilder_2 {
    #[inline]
    pub unsafe fn castState_4(this: *mut Self) -> *mut Domain_DomainBuilder_6 { this as *mut Domain_DomainBuilder_6 }
}

impl Domain {
    #[inline]
    pub unsafe fn create() -> Domain_DomainBuilder_0 { Domain_DomainBuilder_0::new() }

    // ------------- Type and builder method definitions.
    //
    // These methods separate from the type declaration because of
    // https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    // mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_ProtocolObject_Domain.base.vptr = &raw const Domain_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Domain.base.vptr = &raw const Domain_VTABLE.0.1.slots as *const rt::Table;
        String16::dtor(&raw mut (*this).m_version);
        String16::dtor(&raw mut (*this).m_name);
        crate::gen_::include::inspector::Schema::Domain::dtor(&raw mut (*this).base_Domain);
        ProtocolObject_Domain::dtor(this as *mut ProtocolObject_Domain);
    }

    #[inline]
    pub unsafe fn setName(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_name, value);
    }

    #[inline]
    pub unsafe fn setVersion(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_version, value);
    }
}

impl Domain_DomainBuilder_0 {
    #[inline]
    pub unsafe fn setName(this: *mut Self, value: *const String16) -> *mut Domain_DomainBuilder_2 {
        Domain::setName((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl Domain_DomainBuilder_2 {
    #[inline]
    pub unsafe fn setVersion(this: *mut Self, value: *const String16) -> *mut Domain_DomainBuilder_6 {
        Domain::setVersion((*this).m_result.op_arrow(), value);
        Self::castState_4(this)
    }
}

impl Domain {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject_Domain) = ProtocolObject_Domain::new();
        (*this).base_Domain = crate::gen_::include::inspector::Schema::Domain::new();
        (*this).base_ProtocolObject_Domain.base.vptr = &raw const Domain_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Domain.base.vptr = &raw const Domain_VTABLE.0.1.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_name);
        String16::ctor(&raw mut (*this).m_version);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_vtable {
    pub destroy: unsafe fn(*mut Backend),
    pub delete: unsafe fn(*mut Backend),
    pub getDomains: unsafe fn(*mut DispatchResponse, *mut Backend, *mut unique_ptr_vector_unique_ptr_Domain),
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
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
        getDomains: |p0, p1, p2| rt::pure_virtual(),
        disable: Backend::disable,
    },
},));

impl Backend {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Backend_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn disable(ret: *mut DispatchResponse, this: *mut Self) { DispatchResponse::Success(ret); }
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
