// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/frontend_channel.h

/// =============================================================================
/// FrontendChannel - For sending notifications and responses to protocol clients
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontendChannel {
    pub vptr: *const rt::Table,
}

impl FrontendChannel {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const FRONTEND_CHANNEL_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontendChannelVtable {
    pub destroy: unsafe fn(*mut FrontendChannel),
    pub delete: unsafe fn(*mut FrontendChannel),
    pub send_protocol_response: unsafe fn(*mut FrontendChannel, i32, usize),
    pub send_protocol_notification: unsafe fn(*mut FrontendChannel, usize),
    pub flush_protocol_notifications: unsafe fn(*mut FrontendChannel),
}

pub static FRONTEND_CHANNEL_VTABLE: rt::Const<(rt::VTable<FrontendChannelVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrontendChannelVtable {
        destroy: FrontendChannel::destroy,
        delete: |p0| unsafe {
            FrontendChannel::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        send_protocol_response: |p0, p1, p2| rt::pure_virtual(),
        send_protocol_notification: |p0, p1| rt::pure_virtual(),
        flush_protocol_notifications: |p0| rt::pure_virtual(),
    },
},));
