// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Schema.cpp, gen/src/inspector/protocol/Schema.h

use crate::gen_::include::inspector::Schema;
use crate::lib::initializer_list::InitializerListU8;
use crate::lib::memory::{
    ConstructWithFrontendChannel, Delete, allocator, default_delete, make_unique_frontend_channel, unique_ptr,
};
use crate::lib::span::span;
use crate::lib::utility::{PairU8SpanU8, pair};
use crate::lib::vector::{VectorDomain_2, VectorU8Pair, vector};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraitsString16;
use crate::src::inspector::v8_schema_agent_impl::V8SchemaAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::encode_indefinite_length_map_start;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, UberDispatcher, WeakPtr,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::find_by_first_with_default_value_member_6;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    AppendSerialized, ContainerSerializer, DeserializableProtocolObject, DeserializerDescriptor,
    DeserializerDescriptorField, DeserializerDescriptor_2, DeserializerState, New, ObjectSerializer, ProtocolObject,
    ProtocolTypeTraitsVector, v8_crdtp_serialize_field,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{make_span, span_from};
use rt::offset_of;

// ------------- Forward and enum declarations.

// ------------- Type and builder declarations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain {
    pub base_protocol_object: ProtocolObject<Domain>,
    pub base_domain: Schema::Domain,
    pub m_name: String16,
    pub m_version: String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainBuilder<const STATE: i32> {
    pub m_result: unique_ptr<Domain, default_delete<Domain>>,
}

impl DomainBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<Domain, default_delete<Domain>> {
        unique_ptr::<Domain, default_delete<Domain>>::new_move(&raw mut (*this).m_result)
    }
}

impl DomainBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<Domain, default_delete<Domain>>::with_p(rt::new_at(
                rt::operator_new(size_of::<Domain>()) as *mut Domain,
                Domain::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Domain, default_delete<Domain>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) -> *mut DomainBuilder<2> {
        Domain::set_name((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> DomainBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut DomainBuilder<N> { this as *mut DomainBuilder<N> }
}

impl rt::Destroy for DomainBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DomainBuilder<0>) { DomainBuilder::<0>::destroy(this) }
}

impl Domain {
    #[inline]
    pub unsafe fn create() -> DomainBuilder<0> { DomainBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainVtable {
    pub append_serialized: unsafe fn(*const Domain, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut Domain),
    pub delete: unsafe fn(*mut Domain),
}

#[cfg(not(feature = "libv8.so"))]
pub static DOMAIN_VTABLE: rt::Const<(rt::VTable<DomainVtable>, rt::VTable<Schema::DomainVtable>)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DomainVtable {
            append_serialized: Domain::append_serialized,
            destroy: Domain::destroy,
            delete: |p0| unsafe {
                Domain::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Domain, base_domain) as isize),
        type_info: std::ptr::null(),
        slots: Schema::DomainVtable {
            append_serialized: |p0, p1| unsafe {
                Domain::append_serialized((p0 as *const u8).sub(offset_of!(Domain, base_domain)) as *const Domain, p1)
            },
            destroy: |p0| unsafe {
                Domain::destroy((p0 as *mut u8).sub(offset_of!(Domain, base_domain)) as *mut Domain)
            },
            delete: |p0| unsafe {
                Domain::destroy((p0 as *mut u8).sub(offset_of!(Domain, base_domain)) as *mut Domain);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(Domain, base_domain)) as *mut rt::c_void);
            },
        },
    },
));

impl Domain {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DomainVtable)).delete)(this) }

    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_protocol_object.base.vptr = rt::table!(DOMAIN_VTABLE);
        (*this).base_domain.base.vptr = rt::table!(DOMAIN_VTABLE, 1);
        String16::destroy(&raw mut (*this).m_version);
        String16::destroy(&raw mut (*this).m_name);
        Schema::Domain::destroy(rt::base_after::<ProtocolObject<Self>, _, _>(this));
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(Domain as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Domain {
    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_version(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_version, value);
    }
}

impl DomainBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_version(this: *mut Self, value: *const String16) -> *mut DomainBuilder<6> {
        Domain::set_version((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl Domain {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base_protocol_object: ProtocolObject::<Self>::new(),
            base_domain: Schema::Domain::new(),
            m_name: String16::new(),
            m_version: String16::new(),
        };
        this.base_protocol_object.base.vptr = rt::table!(DOMAIN_VTABLE);
        this.base_domain.base.vptr = rt::table!(DOMAIN_VTABLE, 1);
        this
    }
}

rt::forward!(Domain as New: new() -> Self = Self::new);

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

    #[inline]
    pub unsafe fn disable(ret: *mut DispatchResponse, this: *mut Self) { DispatchResponse::success(ret); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackendVtable {
    pub destroy: unsafe fn(*mut Backend),
    pub delete: unsafe fn(*mut Backend),
    pub get_domains:
        unsafe fn(*mut DispatchResponse, *mut Backend, *mut unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>>),
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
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
        get_domains: |p0, p1, p2| rt::pure_virtual(),
        disable: Backend::disable,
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

pub static DOMAIN_NAME: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"Schema"));

pub static COMMAND_PREFIX: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"Schema."));

pub static METAINFO_VERSION: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

impl Domain {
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

rt::forward!(Domain as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"name".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(DomainDeserializerDescriptorClosure::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"version".as_ptr(), __size: 7, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(DomainDeserializerDescriptorClosure_2::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl DomainDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut Domain)).m_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl DomainDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut Domain)).m_version)
    }
}

pub static S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Domain {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(rt::literal(b"name\0"), &raw const (*this).m_name, serializer);
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<8>(rt::literal(b"version\0")),
            &raw const (*this).m_version,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

rt::forward!(Domain as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl Schema::Domain {
    pub unsafe fn from_binary(data: *const u8, length: usize) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::from_unique_ptr_2::<Domain, ProtocolObject<Domain>>(
            &mut rt::scoped(DeserializableProtocolObject::<Domain>::from_binary(data, length)).0,
        )
    }
}

impl Frontend {
    // ------------- Enum values from params.

    // ------------- Frontend notifications.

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
            VectorU8Pair::from_initializer_list_initializer_list_5(InitializerListU8::of(&[pair::<
                span<u8, *const u8>,
                rt::MemberFn,
            >::with_u1_2(
                span_from(c"getDomains".as_ptr()),
                &mut rt::MemberFn::new(
                    DomainDispatcherImpl::get_domains as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                ),
            )])),
        );
        *COMMAND_BY_NAME_COMMANDS.p() = commands;
        COMMAND_BY_NAME_COMMANDS_GUARD.end();
    }
    find_by_first_with_default_value_member_6(*COMMAND_BY_NAME_COMMANDS.p(), command_name, rt::zeroed!(rt::MemberFn))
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

    pub unsafe fn get_domains(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::scoped!(unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>>, out_domains = unique_ptr::<VectorDomain_2, default_delete<VectorDomain_2>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8SchemaAgentImpl::get_domains(response, (*this).m_backend as *mut V8SchemaAgentImpl, &raw mut out_domains);
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>>,
                    VectorDomain_2,
                    ProtocolTypeTraitsVector<VectorDomain_2>,
                >(serializer, make_span::<8>(rt::literal(b"domains\0")), out_domains);
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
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
            span_from(c"Schema".as_ptr()),
            sorted_redirects(),
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr::<
                unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>,
                DomainDispatcherImpl,
            >(&raw mut dispatcher),
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/gen/src/inspector/protocol/Schema.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
