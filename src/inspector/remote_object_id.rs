// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/remote-object-id.cc, src/inspector/remote-object-id.h

use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::src::inspector::string_16::String16;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(RemoteObjectId, base: RemoteObjectIdBase);

impl RemoteObjectId {
    #[inline]
    pub unsafe fn construct(&self) { RemoteObjectIdBase::construct(self); }

    #[inline]
    pub unsafe fn id(self) -> i32 { self.m_id }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteCallFrameId {
    pub base: RemoteObjectIdBase,
}

rt::derives!(RemoteCallFrameId, base: RemoteObjectIdBase);

impl RemoteCallFrameId {
    #[inline]
    pub unsafe fn construct(&self) { RemoteObjectIdBase::construct(self); }

    #[inline]
    pub unsafe fn frame_ordinal(self) -> i32 { self.m_id }
}

pub unsafe fn serialize_id(ret: Ptr<String16>, isolate_id: usize, injected_script_id: i32, id: i32) {
    rt::object!(t = String16::from_integer64(isolate_id as isize));
    rt::object!(t_2 = String16::from_integer(injected_script_id));
    rt::object!(t_3 = String16::from_integer(id));
    String16::concat_str(ret, t, c".".p(), t_2, c".".p(), t_3);
}

impl RemoteObjectIdBase {
    pub unsafe fn construct(&self) {
        self.m().m_isolate_id = 0;
        self.m().m_injected_script_id = 0;
        self.m().m_id = 0;
    }

    pub unsafe fn parse_id(&self, object_id: Ptr<String16>) -> bool {
        let dot = b'.' as u16;
        let mut first_dot_pos = object_id.find_u16(dot, 0);
        if first_dot_pos == String16::NOT_FOUND {
            return false;
        }
        let mut ok = false;
        let isolate_id: isize = {
            rt::object!(String16, t = object_id.substring(0, first_dot_pos));
            t.to_integer64(ok.p())
        };
        if !ok {
            return false;
        }
        first_dot_pos += 1;
        let mut second_dot_pos = object_id.find_u16(dot, first_dot_pos);
        if second_dot_pos == String16::NOT_FOUND {
            return false;
        }
        let injected_script_id: i32 = {
            rt::object!(String16, t = object_id.substring(first_dot_pos, second_dot_pos.wrapping_sub(first_dot_pos)));
            t.to_integer(ok.p())
        };
        if !ok {
            return false;
        }
        second_dot_pos += 1;
        let id: i32 = {
            rt::object!(String16, t = object_id.substring(second_dot_pos, (2147483647u32 * 2 + 1) as usize));
            t.to_integer(ok.p())
        };
        if !ok {
            return false;
        }
        self.m().m_isolate_id = isolate_id as usize;
        self.m().m_injected_script_id = injected_script_id;
        self.m().m_id = id;
        true
    }
}

impl RemoteObjectId {
    pub unsafe fn parse(
        ret: Ptr<DispatchResponse>,
        object_id: Ptr<String16>,
        result: Ptr<unique_ptr<Self, default_delete<Self>>>,
    ) {
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        *p.m() = rt::zeroed!(Self);
        p.construct();
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, remote_object_id = unique_ptr::<Self, default_delete<Self>>::with_ptr(p));
        if !remote_object_id.parse_id(object_id) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Invalid remote object id".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        result.assign_move_unique_ptr_move(remote_object_id.p());
        DispatchResponse::success(ret);
    }

    pub unsafe fn serialize(ret: Ptr<String16>, isolate_id: usize, injected_script_id: i32, id: i32) {
        serialize_id(ret, isolate_id, injected_script_id, id);
    }
}

impl RemoteCallFrameId {
    pub unsafe fn parse(
        ret: Ptr<DispatchResponse>,
        object_id: Ptr<String16>,
        result: Ptr<unique_ptr<Self, default_delete<Self>>>,
    ) {
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        *p.m() = rt::zeroed!(Self);
        p.construct();
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, remote_call_frame_id = unique_ptr::<Self, default_delete<Self>>::with_ptr(p));
        if !remote_call_frame_id.parse_id(object_id) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Invalid call frame id".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        result.assign_move_unique_ptr_move(remote_call_frame_id.p());
        DispatchResponse::success(ret);
    }

    pub unsafe fn serialize(ret: Ptr<String16>, isolate_id: usize, injected_script_id: i32, frame_ordinal: i32) {
        serialize_id(ret, isolate_id, injected_script_id, frame_ordinal);
    }
}
