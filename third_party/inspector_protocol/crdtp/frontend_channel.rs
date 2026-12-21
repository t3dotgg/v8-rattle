// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/frontend_channel.h

use std::ptr;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use rt::{Place as _, Ptr, Text as _};

/// =============================================================================
/// FrontendChannel - For sending notifications and responses to protocol clients
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontendChannel {
    pub vptr: Ptr<rt::Table>,
}

impl FrontendChannel {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(FRONTEND_CHANNEL_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Sends protocol responses and notifications. The |call_id| parameter is
    /// seemingly redundant because it's also included in the message, but
    /// responses may be sent from an untrusted source to a trusted process (e.g.
    /// from Chromium's renderer (blink) to the browser process), which needs
    /// to be able to match the response to an earlier request without parsing the
    /// message.
    #[inline(always)]
    pub unsafe fn send_protocol_response(
        &self,
        call_id: i32,
        message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        ((*self.p().cast::<Ptr<FrontendChannelVtable>>()).send_protocol_response)(
            self.p().raw(),
            call_id,
            rt::same_bytes(message),
        )
    }

    #[inline(always)]
    pub unsafe fn send_protocol_notification(&self, message: unique_ptr<Serializable, default_delete<Serializable>>) {
        ((*self.p().cast::<Ptr<FrontendChannelVtable>>()).send_protocol_notification)(
            self.p().raw(),
            rt::same_bytes(message),
        )
    }

    /// Session implementations may queue notifications for performance or
    /// other considerations; this is a hook for domain handlers to manually flush.
    #[inline(always)]
    pub unsafe fn flush_protocol_notifications(&self) {
        ((*self.p().cast::<Ptr<FrontendChannelVtable>>()).flush_protocol_notifications)(self.p().raw())
    }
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
    type_info: ptr::null(),
    slots: FrontendChannelVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        send_protocol_response: |p0, p1, p2| rt::pure_virtual(),
        send_protocol_notification: |p0, p1| rt::pure_virtual(),
        flush_protocol_notifications: |p0| rt::pure_virtual(),
    },
},));
