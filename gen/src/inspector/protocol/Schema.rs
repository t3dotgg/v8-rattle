// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Schema.cpp, gen/src/inspector/protocol/Schema.h

use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Domain_886c1, __Cr_unique_ptr_Domain_c2cac, unique_ptr_DomainDispatcher, unique_ptr_Serializable,
    unique_ptr_vector_unique_ptr_Domain,
};
use crate::lib::__utility::pair::pair_span_const_u8_member;
use crate::lib::__vector::vector::{
    vector_JsType, vector_pair_span_const_u8_member, vector_pair_span_const_u8_span_const_u8,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::copies::lib::__memory::unique_ptr::__Cr_make_unique_DomainDispatcherImpl_0_FrontendChannel_ptr_Backend_ptr_712_f574c;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraits_String16;
use crate::src::inspector::v8_schema_agent_impl::V8SchemaAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::EncodeIndefiniteLengthMapStart;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, DomainDispatcher_WeakPtr, UberDispatcher,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::FindByFirst_T;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::{FrontendChannel, FrontendChannel_vtable};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    ContainerSerializer, DeserializableProtocolObject, DeserializerDescriptor, DeserializerDescriptor_Field,
    DeserializerState, ObjectSerializer, ProtocolObject,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{MakeSpan, SpanFrom};
use rt::offset_of;

// ------------- Enum values from types.

pub static Metainfo_domainName: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"Schema"));

pub static Metainfo_commandPrefix: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"Schema."));

pub static Metainfo_version: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

pub static Domain_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> = rt::Const::new([
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> { __data_: c"name".as_ptr(), __size_: 4, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(Domain_deserializer_descriptor_Lambda_30::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"version".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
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
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<5>(rt::literal(b"name\0")),
            &raw const (*this).m_name,
        );
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<8>(rt::literal(b"version\0")),
            &raw const (*this).m_version,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

impl crate::gen_::include::inspector::Schema::Domain {
    pub unsafe fn fromBinary(data: *const u8, length: usize) -> __Cr_unique_ptr_Domain_c2cac {
        __Cr_unique_ptr_Domain_c2cac::new_Domain_e1be(
            &mut rt::scoped(DeserializableProtocolObject::<Domain>::v8_crdtp_FromBinary_u8_ptr_usize_841bf(
                data, length,
            ))
            .0,
        )
    }
}

impl Frontend {
    // ------------- Enum values from params.

    // ------------- Frontend notifications.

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
                __begin_: &[pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                    SpanFrom(c"getDomains".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::getDomains as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                )] as *const [pair_span_const_u8_member; 1]
                    as *const pair_span_const_u8_member,
                __size_: 1,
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

    pub unsafe fn getDomains(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        let mut out_domains = unique_ptr_vector_unique_ptr_Domain::new_157();
        let _out_domains = rt::guard(&raw mut out_domains);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8SchemaAgentImpl::getDomains(response, (*this).m_backend as *mut V8SchemaAgentImpl, &raw mut out_domains);
        let _response = rt::guard(response);
        if DispatchResponse::IsFallThrough(response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            let mut result = unique_ptr_Serializable::new_157();
            let _result = rt::guard(&raw mut result);
            if DispatchResponse::IsSuccess(response) {
                rt::local!(serializer, ObjectSerializer);
                ObjectSerializer::ctor(serializer);
                let _serializer = rt::guard(serializer);
                ObjectSerializer::AddField_2776(serializer, MakeSpan::<8>(rt::literal(b"domains\0")), out_domains);
                unique_ptr_Serializable::op_assign_unique_ptr_Serializable_ref(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::Finish(serializer)).0,
                );
            } else {
                unique_ptr_Serializable::op_assign_unique_ptr_Serializable_ref(
                    &raw mut result,
                    &mut rt::scoped(Serializable::From(&mut rt::scoped(vector_JsType::new()).0)).0,
                );
            }
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                response,
                unique_ptr_Serializable::new(&raw mut result),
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
        let mut dispatcher = __Cr_make_unique_DomainDispatcherImpl_0_FrontendChannel_ptr_Backend_ptr_712_f574c(
            UberDispatcher::channel(uber),
            backend,
        );
        let _dispatcher = rt::guard(&raw mut dispatcher);
        UberDispatcher::WireBackend(
            uber,
            SpanFrom(c"Schema".as_ptr()),
            SortedRedirects(),
            unique_ptr_DomainDispatcher::__Cr_new_T_192_5224d::<DomainDispatcherImpl>(&raw mut dispatcher),
        );
    }
}

// ------------- Forward and enum declarations.

// ------------- Type and builder declarations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_vtable {
    pub AppendSerialized: unsafe fn(*const Domain, *mut vector_JsType),
    pub destroy: unsafe fn(*mut Domain),
    pub delete: unsafe fn(*mut Domain),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain {
    pub base_ProtocolObject_Domain: ProtocolObject<Domain>,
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
        offset_to_top: -(offset_of!(Domain, base_Domain) as isize),
        type_info: std::ptr::null(),
        slots: crate::gen_::include::inspector::Schema::Domain_vtable {
            AppendSerialized: |p0, p1| unsafe {
                Domain::AppendSerialized((p0 as *const u8).sub(offset_of!(Domain, base_Domain)) as *const Domain, p1)
            },
            destroy: |p0| unsafe { Domain::dtor((p0 as *mut u8).sub(offset_of!(Domain, base_Domain)) as *mut Domain) },
            delete: |p0| unsafe {
                Domain::dtor((p0 as *mut u8).sub(offset_of!(Domain, base_Domain)) as *mut Domain);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(Domain, base_Domain)) as *mut rt::c_void);
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_DomainBuilder<const STATE: i32> {
    pub m_result: __Cr_unique_ptr_Domain_886c1,
}

impl rt::Destroy for Domain_DomainBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_DomainBuilder<0>) { Domain_DomainBuilder::<0>::dtor(this) }
}

impl Domain_DomainBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_Domain_886c1::__Cr_dtor_71474(&raw mut (*this).m_result); }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<Domain>()) as *mut Domain;
        Domain::ctor(p_1);
        Self { m_result: __Cr_unique_ptr_Domain_886c1::new_165(p_1) }
    }

    /// Defined below
    #[inline]
    pub unsafe fn setName(this: *mut Self, value: *const String16) -> *mut Domain_DomainBuilder<2> {
        Domain::setName((*this).m_result.op_arrow(), value);
        Self::castState::<2>(this)
    }
}

impl Domain_DomainBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> __Cr_unique_ptr_Domain_886c1 {
        __Cr_unique_ptr_Domain_886c1::new(&raw mut (*this).m_result)
    }
}

impl<const STATE: i32> Domain_DomainBuilder<STATE> {
    #[inline]
    pub unsafe fn castState<const N: i32>(this: *mut Self) -> *mut Domain_DomainBuilder<N> {
        this as *mut Domain_DomainBuilder<N>
    }
}

impl Domain {
    #[inline]
    pub unsafe fn create() -> Domain_DomainBuilder<0> { Domain_DomainBuilder::<0>::new() }

    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_ProtocolObject_Domain.base.vptr = &raw const Domain_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Domain.base.vptr = &raw const Domain_VTABLE.0.1.slots as *const rt::Table;
        String16::dtor(&raw mut (*this).m_version);
        String16::dtor(&raw mut (*this).m_name);
        crate::gen_::include::inspector::Schema::Domain::dtor(&raw mut (*this).base_Domain);
        ProtocolObject::<Self>::v8_crdtp_dtor_092ec(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setName(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setVersion(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_version, value);
    }
}

impl Domain_DomainBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn setVersion(this: *mut Self, value: *const String16) -> *mut Domain_DomainBuilder<6> {
        Domain::setVersion((*this).m_result.op_arrow(), value);
        Self::castState::<6>(this)
    }
}

impl Domain {
    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_b1207();
        (*this).base_Domain = crate::gen_::include::inspector::Schema::Domain::new();
        (*this).base_ProtocolObject_Domain.base.vptr = &raw const Domain_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Domain.base.vptr = &raw const Domain_VTABLE.0.1.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_name);
        String16::ctor(&raw mut (*this).m_version);
    }
}

// ------------- Backend interface.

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
