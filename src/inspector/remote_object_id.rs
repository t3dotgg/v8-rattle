// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/remote-object-id.cc, src/inspector/remote-object-id.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{unique_ptr_RemoteCallFrameId, unique_ptr_RemoteObjectId};
use crate::lib::string::basic_string;
use crate::src::inspector::string_16::String16;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;

pub unsafe fn serializeId(ret: *mut String16, isolateId: usize, injectedScriptId: i32, id: i32) {
    {
        rt::temp!(t_1, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_3, String16);
        String16::fromInteger64(t_1.p(), isolateId as isize);
        String16::concat_String16_ddb9(
            ret,
            t_1.live(),
            c".".as_ptr(),
            {
                String16::fromInteger(t_2.p(), injectedScriptId);
                t_2.live()
            },
            c".".as_ptr(),
            {
                String16::fromInteger(t_3.p(), id);
                t_3.live()
            },
        );
    }
}

impl RemoteObjectIdBase {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).m_isolateId = 0;
        (*this).m_injectedScriptId = 0;
        (*this).m_id = 0;
    }

    pub unsafe fn parseId(this: *mut Self, objectId: *const String16) -> bool {
        let dot = b'.' as u16;
        let mut firstDotPos = String16::find(objectId, dot, 0);
        if firstDotPos == String16::kNotFound {
            return false;
        }
        let mut ok = false;
        let isolateId: isize = {
            rt::temp!(t_1, String16);
            String16::substring(t_1.p(), objectId, 0, firstDotPos);
            String16::toInteger64(t_1.live(), &raw mut ok)
        };
        if !ok {
            return false;
        }
        firstDotPos = firstDotPos.wrapping_add(1);
        let mut secondDotPos = String16::find(objectId, dot, firstDotPos);
        if secondDotPos == String16::kNotFound {
            return false;
        }
        let injectedScriptId: i32 = {
            rt::temp!(t_2, String16);
            String16::substring(t_2.p(), objectId, firstDotPos, secondDotPos.wrapping_sub(firstDotPos));
            String16::toInteger(t_2.live(), &raw mut ok)
        };
        if !ok {
            return false;
        }
        secondDotPos = secondDotPos.wrapping_add(1);
        let id: i32 = {
            rt::temp!(t_3, String16);
            String16::substring(t_3.p(), objectId, secondDotPos, (2147483647u32 * 2 + 1) as usize);
            String16::toInteger(t_3.live(), &raw mut ok)
        };
        if !ok {
            return false;
        }
        (*this).m_isolateId = isolateId as usize;
        (*this).m_injectedScriptId = injectedScriptId;
        (*this).m_id = id;
        true
    }
}

impl RemoteObjectId {
    pub unsafe fn parse(ret: *mut DispatchResponse, objectId: *const String16, result: *mut unique_ptr_RemoteObjectId) {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        *p_1 = rt::zeroed!(Self);
        Self::ctor(p_1);
        let mut remoteObjectId = unique_ptr_RemoteObjectId::new_165(p_1);
        let _remoteObjectId = rt::guard(&raw mut remoteObjectId);
        if !RemoteObjectIdBase::parseId(remoteObjectId.op_arrow() as *mut RemoteObjectIdBase, objectId) {
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_2.p(), c"Invalid remote object id".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        unique_ptr_RemoteObjectId::__Cr_op_assign_T_93b4f(result, &raw mut remoteObjectId);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn serialize(ret: *mut String16, isolateId: usize, injectedScriptId: i32, id: i32) {
        serializeId(ret, isolateId, injectedScriptId, id);
    }
}

impl RemoteCallFrameId {
    pub unsafe fn parse(
        ret: *mut DispatchResponse,
        objectId: *const String16,
        result: *mut unique_ptr_RemoteCallFrameId,
    ) {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        *p_1 = rt::zeroed!(Self);
        Self::ctor(p_1);
        let mut remoteCallFrameId = unique_ptr_RemoteCallFrameId::new_165(p_1);
        let _remoteCallFrameId = rt::guard(&raw mut remoteCallFrameId);
        if !RemoteObjectIdBase::parseId(remoteCallFrameId.op_arrow() as *mut RemoteObjectIdBase, objectId) {
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_2.p(), c"Invalid call frame id".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        unique_ptr_RemoteCallFrameId::__Cr_op_assign_T_93b4f(result, &raw mut remoteCallFrameId);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn serialize(ret: *mut String16, isolateId: usize, injectedScriptId: i32, frameOrdinal: i32) {
        serializeId(ret, isolateId, injectedScriptId, frameOrdinal);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectIdBase {
    pub m_isolateId: usize,
    pub m_injectedScriptId: i32,
    pub m_id: i32,
}

impl RemoteObjectIdBase {
    #[inline]
    pub unsafe fn isolateId(self) -> usize { self.m_isolateId }

    #[inline]
    pub unsafe fn contextId(self) -> i32 { self.m_injectedScriptId }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectId {
    pub base: RemoteObjectIdBase,
}

impl RemoteObjectId {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { RemoteObjectIdBase::ctor(this as *mut RemoteObjectIdBase); }

    #[inline]
    pub unsafe fn id(self) -> i32 { self.base.m_id }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteCallFrameId {
    pub base: RemoteObjectIdBase,
}

impl RemoteCallFrameId {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { RemoteObjectIdBase::ctor(this as *mut RemoteObjectIdBase); }

    #[inline]
    pub unsafe fn frameOrdinal(self) -> i32 { self.base.m_id }
}
