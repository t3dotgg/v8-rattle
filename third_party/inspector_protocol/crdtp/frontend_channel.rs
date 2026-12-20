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
pub struct FrontendChannel_vtable {
    pub destroy: unsafe fn(*mut FrontendChannel),
    pub delete: unsafe fn(*mut FrontendChannel),
    pub SendProtocolResponse: unsafe fn(*mut FrontendChannel, i32, usize),
    pub SendProtocolNotification: unsafe fn(*mut FrontendChannel, usize),
    pub FlushProtocolNotifications: unsafe fn(*mut FrontendChannel),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontendChannel {
    pub vptr: *const rt::Table,
}

pub static FrontendChannel_VTABLE: rt::Const<(rt::VTable<FrontendChannel_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrontendChannel_vtable {
        destroy: FrontendChannel::dtor,
        delete: |p0| unsafe {
            FrontendChannel::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SendProtocolResponse: |p0, p1, p2| rt::pure_virtual(),
        SendProtocolNotification: |p0, p1| rt::pure_virtual(),
        FlushProtocolNotifications: |p0| rt::pure_virtual(),
    },
},));

impl FrontendChannel {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const FrontendChannel_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}
