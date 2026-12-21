// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Schema.cpp, gen/src/inspector/protocol/Schema.h

use std::ptr;
use crate::gen_::include::inspector::Schema;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::span::span;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorDomain_2, VectorU8PairMember, VectorU8PairU8, vector};
use crate::src::copies::lib::memory::make_unique_domain_dispatcher_impl_6;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraitsString16;
use crate::src::inspector::v8_schema_agent_impl::V8SchemaAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::encode_indefinite_length_map_start;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, UberDispatcher, WeakPtr,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::find_by_first_with_default_value;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    AppendSerialized, ContainerSerializer, DeserializableProtocolObject, DeserializerDescriptor,
    DeserializerDescriptorField, DeserializerDescriptor_2, DeserializerState, New, ObjectSerializer, ProtocolObject,
    ProtocolTypeTraitsVector, v8_crdtp_serialize_field,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{make_span, span_from};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(Domain, base_protocol_object: ProtocolObject<Domain>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainBuilder<const STATE: i32> {
    pub m_result: unique_ptr<Domain, default_delete<Domain>>,
}

impl DomainBuilder<6> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<Domain, default_delete<Domain>> { unique_ptr::new_move(self.m_result.p()) }
}

impl DomainBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<Domain>()).cast::<Domain>(),
                Domain::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(&self, value: Ptr<String16>) -> Ptr<DomainBuilder<2>> {
        self.m_result.set_name(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> DomainBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<DomainBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for DomainBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DomainBuilder<0>) { DomainBuilder::<0>::destroy(&*this) }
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
        type_info: ptr::null(),
        slots: DomainVtable {
            append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Domain, base_domain) as isize),
        type_info: ptr::null(),
        slots: Schema::DomainVtable {
            append_serialized: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(Domain, base_domain))
                    .cast::<Domain>()
                    .append_serialized(Ptr::new(p1))
            },
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(Domain, base_domain)).cast::<Domain>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(Domain, base_domain)).cast::<Domain>().destroy();
                rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(Domain, base_domain)).cast::<rt::c_void>());
            },
        },
    },
));

impl Domain {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DomainVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DOMAIN_VTABLE));
        self.m().base_domain.vptr = Ptr::new(rt::table!(DOMAIN_VTABLE, 1));
        self.m_version.destroy();
        self.m_name.destroy();
        rt::base_after!(self.p(), ProtocolObject<Self>, Schema::Domain).destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(&self, value: Ptr<String16>) { self.m_name.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_version(&self, value: Ptr<String16>) { self.m_version.assign(value); }
}

impl DomainBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_version(&self, value: Ptr<String16>) -> Ptr<DomainBuilder<6>> {
        self.m_result.set_version(value);
        self.cast_state::<6>()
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
        this.vptr = Ptr::new(rt::table!(DOMAIN_VTABLE));
        this.base_domain.vptr = Ptr::new(rt::table!(DOMAIN_VTABLE, 1));
        this
    }
}

rt::forward!(Domain as New: new() -> Self = Self::new);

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

    #[inline]
    pub unsafe fn disable(&self, ret: Ptr<DispatchResponse>) { DispatchResponse::success(ret); }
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
    type_info: ptr::null(),
    slots: BackendVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_domains: |p0, p1, p2| rt::pure_virtual(),
        disable: |p0, p1| unsafe { (*p1).disable(Ptr::new(p0)) },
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

pub static DOMAIN_NAME: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"Schema"));

pub static COMMAND_PREFIX: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"Schema."));

pub static METAINFO_VERSION: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

impl Domain {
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

rt::forward!(Domain as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"name".as_ptr()), __size: 4 },
        is_optional: false,
        deserializer: Some(DomainDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"version".as_ptr()), __size: 7 },
        is_optional: false,
        deserializer: Some(DomainDeserializerDescriptorClosure_2::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl DomainDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<Domain>().m_name.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl DomainDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<Domain>().m_version.p())
    }
}

pub static S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Domain {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(Ptr::new(rt::literal(b"name\0")), self.m_name.p(), serializer);
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<8>(Ptr::new(rt::literal(b"version\0"))),
            self.m_version.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(Domain as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl Schema::Domain {
    pub unsafe fn from_binary(data: Ptr<u8>, length: usize) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::from_unique_ptr_2::<_, ProtocolObject<Domain>>(Ptr::to(
            &mut rt::scoped(DeserializableProtocolObject::<Domain>::from_binary(data, length)).0,
        ))
    }
}

impl Frontend {
    // ------------- Enum values from params.

    // ------------- Frontend notifications.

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

    pub unsafe fn get_domains_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).get_domains(Ptr::new(p1)) }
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
            VectorU8PairMember::from_initializer_list_initializer_list(initializer_list::of(&[pair::<
                span<u8>,
                rt::MemberFn,
            >::with_u1_2(
                span_from(c"getDomains".p()),
                Ptr::to(&mut rt::MemberFn::new(
                    DomainDispatcherImpl::get_domains_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                )),
            )])),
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

    pub unsafe fn get_domains(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::scoped!(unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>>, out_domains = unique_ptr::<VectorDomain_2, default_delete<VectorDomain_2>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8SchemaAgentImpl>().get_domains(response, out_domains.p());
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorDomain_2>>(
                    make_span::<8>(Ptr::new(rt::literal(b"domains\0"))),
                    out_domains,
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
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
        rt::scoped!(unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>, dispatcher = make_unique_domain_dispatcher_impl_6(uber.channel(), backend));
        uber.wire_backend(
            span_from(c"Schema".p()),
            sorted_redirects(),
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr(dispatcher.p()),
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/gen/src/inspector/protocol/Schema.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
