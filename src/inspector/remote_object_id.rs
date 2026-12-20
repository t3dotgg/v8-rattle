// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/remote-object-id.cc, src/inspector/remote-object-id.h

use crate::lib::memory::{UniquePtrRemoteCallFrameId, UniquePtrRemoteObjectId, allocator};
use crate::lib::string::basic_string;
use crate::src::inspector::string_16::String16;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectIdBase {
    pub m_isolate_id: usize,
    pub m_injected_script_id: i32,
    pub m_id: i32,
}

impl RemoteObjectIdBase {
    #[inline]
    pub unsafe fn isolate_id(self) -> usize { self.m_isolate_id }

    #[inline]
    pub unsafe fn context_id(self) -> i32 { self.m_injected_script_id }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectId {
    pub base: RemoteObjectIdBase,
}

impl RemoteObjectId {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { RemoteObjectIdBase::construct(this as *mut RemoteObjectIdBase); }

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
    pub unsafe fn construct(this: *mut Self) { RemoteObjectIdBase::construct(this as *mut RemoteObjectIdBase); }

    #[inline]
    pub unsafe fn frame_ordinal(self) -> i32 { self.base.m_id }
}

pub unsafe fn serialize_id(ret: *mut String16, isolate_id: usize, injected_script_id: i32, id: i32) {
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_3, String16);
        String16::from_integer64(t.p(), isolate_id as isize);
        String16::concat_str(
            ret,
            t.live(),
            c".".as_ptr(),
            {
                String16::from_integer(t_2.p(), injected_script_id);
                t_2.live()
            },
            c".".as_ptr(),
            {
                String16::from_integer(t_3.p(), id);
                t_3.live()
            },
        );
    }
}

impl RemoteObjectIdBase {
    pub unsafe fn construct(this: *mut Self) {
        (*this).m_isolate_id = 0;
        (*this).m_injected_script_id = 0;
        (*this).m_id = 0;
    }

    pub unsafe fn parse_id(this: *mut Self, object_id: *const String16) -> bool {
        let dot = b'.' as u16;
        let mut first_dot_pos = String16::find_u16(object_id, dot, 0);
        if first_dot_pos == String16::NOT_FOUND {
            return false;
        }
        let mut ok = false;
        let isolate_id: isize = {
            rt::temp!(t, String16);
            String16::substring(t.p(), object_id, 0, first_dot_pos);
            String16::to_integer64(t.live(), &raw mut ok)
        };
        if !ok {
            return false;
        }
        first_dot_pos += 1;
        let mut second_dot_pos = String16::find_u16(object_id, dot, first_dot_pos);
        if second_dot_pos == String16::NOT_FOUND {
            return false;
        }
        let injected_script_id: i32 = {
            rt::temp!(t, String16);
            String16::substring(t.p(), object_id, first_dot_pos, second_dot_pos.wrapping_sub(first_dot_pos));
            String16::to_integer(t.live(), &raw mut ok)
        };
        if !ok {
            return false;
        }
        second_dot_pos += 1;
        let id: i32 = {
            rt::temp!(t, String16);
            String16::substring(t.p(), object_id, second_dot_pos, (2147483647u32 * 2 + 1) as usize);
            String16::to_integer(t.live(), &raw mut ok)
        };
        if !ok {
            return false;
        }
        (*this).m_isolate_id = isolate_id as usize;
        (*this).m_injected_script_id = injected_script_id;
        (*this).m_id = id;
        true
    }
}

impl RemoteObjectId {
    pub unsafe fn parse(ret: *mut DispatchResponse, object_id: *const String16, result: *mut UniquePtrRemoteObjectId) {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        *p = rt::zeroed!(Self);
        Self::construct(p);
        rt::scoped!(UniquePtrRemoteObjectId, remote_object_id = UniquePtrRemoteObjectId::with_p(p));
        if !RemoteObjectIdBase::parse_id(remote_object_id.arrow() as *mut RemoteObjectIdBase, object_id) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Invalid remote object id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        UniquePtrRemoteObjectId::assign_move_unique_ptr_move_2(result, &raw mut remote_object_id);
        DispatchResponse::success(ret);
    }

    pub unsafe fn serialize(ret: *mut String16, isolate_id: usize, injected_script_id: i32, id: i32) {
        serialize_id(ret, isolate_id, injected_script_id, id);
    }
}

impl RemoteCallFrameId {
    pub unsafe fn parse(
        ret: *mut DispatchResponse,
        object_id: *const String16,
        result: *mut UniquePtrRemoteCallFrameId,
    ) {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        *p = rt::zeroed!(Self);
        Self::construct(p);
        rt::scoped!(UniquePtrRemoteCallFrameId, remote_call_frame_id = UniquePtrRemoteCallFrameId::with_p(p));
        if !RemoteObjectIdBase::parse_id(remote_call_frame_id.arrow() as *mut RemoteObjectIdBase, object_id) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Invalid call frame id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        UniquePtrRemoteCallFrameId::assign_move_unique_ptr_move_2(result, &raw mut remote_call_frame_id);
        DispatchResponse::success(ret);
    }

    pub unsafe fn serialize(ret: *mut String16, isolate_id: usize, injected_script_id: i32, frame_ordinal: i32) {
        serialize_id(ret, isolate_id, injected_script_id, frame_ordinal);
    }
}
