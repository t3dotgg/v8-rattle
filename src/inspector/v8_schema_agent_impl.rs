// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-schema-agent-impl.cc, src/inspector/v8-schema-agent-impl.h

use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Schema::{Backend, Frontend};
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_vector_unique_ptr_Domain};
use crate::lib::__vector::vector::__Cr_vector_unique_ptr_Domain_d7375;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;

impl V8SchemaAgentImpl {
    pub unsafe fn ctor(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        frontendChannel: *mut FrontendChannel,
        state: *mut DictionaryValue,
    ) {
        *(this as *mut Backend) = Backend::new();
        (*this).base.vptr = &raw const V8SchemaAgentImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_session = session;
        (*this).m_frontend = Frontend::new(frontendChannel);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const V8SchemaAgentImpl_VTABLE.0.0.slots as *const rt::Table;
        Backend::dtor(this as *mut Backend);
    }

    pub unsafe fn getDomains(
        ret: *mut DispatchResponse,
        this: *mut Self,
        result: *mut unique_ptr_vector_unique_ptr_Domain,
    ) {
        {
            rt::temp!(t_1, __Cr_vector_unique_ptr_Domain_d7375);
            rt::temp!(t_2, unique_ptr_vector_unique_ptr_Domain);
            V8InspectorSessionImpl::supportedDomainsImpl(t_1.p(), (*this).m_session);
            *t_2.p() = make_unique_T_712::<__Cr_vector_unique_ptr_Domain_d7375>(
                __Cr_vector_unique_ptr_Domain_d7375::__Cr_new_T_8c437(t_1.live()),
            );
            unique_ptr_vector_unique_ptr_Domain::op_assign_unique_ptr_vector_unique_ptr_Domain_ref(result, t_2.live());
        }
        DispatchResponse::Success(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8SchemaAgentImpl {
    pub base: Backend,
    pub m_session: *mut V8InspectorSessionImpl,
    pub m_frontend: Frontend,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8SchemaAgentImpl_vtable {
    pub destroy: unsafe fn(*mut V8SchemaAgentImpl),
    pub delete: unsafe fn(*mut V8SchemaAgentImpl),
    pub getDomains: unsafe fn(*mut DispatchResponse, *mut V8SchemaAgentImpl, *mut unique_ptr_vector_unique_ptr_Domain),
    pub disable: unsafe fn(*mut DispatchResponse, *mut V8SchemaAgentImpl),
}

pub static V8SchemaAgentImpl_VTABLE: rt::Const<(rt::VTable<V8SchemaAgentImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8SchemaAgentImpl_vtable {
            destroy: V8SchemaAgentImpl::dtor,
            delete: |p0| unsafe {
                V8SchemaAgentImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            getDomains: V8SchemaAgentImpl::getDomains,
            disable: |p0, p1| unsafe { Backend::disable(p0, p1 as *mut Backend) },
        },
    },));
