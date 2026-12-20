// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-schema-agent-impl.cc, src/inspector/v8-schema-agent-impl.h

use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Schema::{Backend, Frontend};
use crate::lib::memory::{Delete, default_delete, make_unique, unique_ptr};
use crate::lib::vector::VectorDomain_2;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8SchemaAgentImpl {
    pub base: Backend,
    pub m_session: *mut V8InspectorSessionImpl,
    pub m_frontend: Frontend,
}

impl V8SchemaAgentImpl {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const V8SchemaAgentImplVtable)).delete)(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8SchemaAgentImplVtable {
    pub destroy: unsafe fn(*mut V8SchemaAgentImpl),
    pub delete: unsafe fn(*mut V8SchemaAgentImpl),
    pub get_domains: unsafe fn(
        *mut DispatchResponse,
        *mut V8SchemaAgentImpl,
        *mut unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>>,
    ),
    pub disable: unsafe fn(*mut DispatchResponse, *mut V8SchemaAgentImpl),
}

pub static V8_SCHEMA_AGENT_IMPL_VTABLE: rt::Const<(rt::VTable<V8SchemaAgentImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8SchemaAgentImplVtable {
            destroy: V8SchemaAgentImpl::destroy,
            delete: |p0| unsafe {
                V8SchemaAgentImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_domains: V8SchemaAgentImpl::get_domains,
            disable: |p0, p1| unsafe { Backend::disable(p0, p1 as *mut Backend) },
        },
    },));

rt::forward!(V8SchemaAgentImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl V8SchemaAgentImpl {
    pub unsafe fn construct(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        frontend_channel: *mut FrontendChannel,
        state: *mut DictionaryValue,
    ) {
        *(this as *mut Backend) = Backend::new();
        (*this).base.vptr = rt::table!(V8_SCHEMA_AGENT_IMPL_VTABLE);
        (*this).m_session = session;
        (*this).m_frontend = Frontend::new(frontend_channel);
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(V8_SCHEMA_AGENT_IMPL_VTABLE);
        Backend::destroy(this as *mut Backend);
    }

    pub unsafe fn get_domains(
        ret: *mut DispatchResponse,
        this: *mut Self,
        result: *mut unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>>,
    ) {
        {
            rt::temp!(t, VectorDomain_2);
            rt::temp!(t_2, unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>>);
            V8InspectorSessionImpl::supported_domains_impl(t.p(), (*this).m_session);
            *t_2.p() = make_unique::<VectorDomain_2, unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>>>(
                VectorDomain_2::new_move(t.live()),
            );
            unique_ptr::<VectorDomain_2, default_delete<VectorDomain_2>>::assign_move_vector(result, t_2.live());
        }
        DispatchResponse::success(ret);
    }
}
