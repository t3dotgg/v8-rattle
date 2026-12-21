// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-schema-agent-impl.cc, src/inspector/v8-schema-agent-impl.h

use std::ptr;
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Schema::{Backend, Frontend};
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::vector::VectorDomain_2;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8SchemaAgentImpl {
    pub base: Backend,
    pub m_session: Ptr<V8InspectorSessionImpl>,
    pub m_frontend: Frontend,
}

rt::derives!(V8SchemaAgentImpl, base: Backend);

impl V8SchemaAgentImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<V8SchemaAgentImplVtable>>()).delete)(self.p().raw()) }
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
        type_info: ptr::null(),
        slots: V8SchemaAgentImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_domains: |p0, p1, p2| unsafe { (*p1).get_domains(Ptr::new(p0), Ptr::new(p2)) },
            disable: |p0, p1| unsafe { Ptr::new(p1 as *mut Backend).disable(Ptr::new(p0)) },
        },
    },));

impl V8SchemaAgentImpl {
    pub unsafe fn construct(
        &self,
        session: Ptr<V8InspectorSessionImpl>,
        frontend_channel: Ptr<FrontendChannel>,
        state: Ptr<DictionaryValue>,
    ) {
        *self.p().cast::<Backend>().m() = Backend::new();
        self.m().vptr = Ptr::new(rt::table!(V8_SCHEMA_AGENT_IMPL_VTABLE));
        self.m().m_session = session;
        self.m().m_frontend = Frontend::new(frontend_channel);
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(V8_SCHEMA_AGENT_IMPL_VTABLE));
        Backend::destroy(self);
    }

    pub unsafe fn get_domains(
        &self,
        ret: Ptr<DispatchResponse>,
        result: Ptr<unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>>>,
    ) {
        {
            rt::object!(VectorDomain_2, t = self.m_session.supported_domains_impl());
            rt::scoped!(unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>>, t_2 = make_unique::<_, unique_ptr<VectorDomain_2, default_delete<VectorDomain_2>>>(VectorDomain_2::new_move(t)));
            result.assign_move::<(), (), ()>(t_2.p());
        }
        DispatchResponse::success(ret);
    }
}
