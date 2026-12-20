// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/parser_handler.h

use crate::lib::span::__Cr_span_af3c9;
use crate::third_party::inspector_protocol::crdtp::status::Status;

/// Handler interface for parser events emitted by a streaming parser.
/// See cbor::NewCBOREncoder, cbor::ParseCBOR, json::NewJSONEncoder,
/// json::ParseJSON.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserHandler_vtable {
    pub destroy: unsafe fn(*mut ParserHandler),
    pub delete: unsafe fn(*mut ParserHandler),
    pub HandleMapBegin: unsafe fn(*mut ParserHandler),
    pub HandleMapEnd: unsafe fn(*mut ParserHandler),
    pub HandleArrayBegin: unsafe fn(*mut ParserHandler),
    pub HandleArrayEnd: unsafe fn(*mut ParserHandler),
    pub HandleString8: unsafe fn(*mut ParserHandler, __Cr_span_af3c9<u8, *const u8>),
    pub HandleString16: unsafe fn(*mut ParserHandler, __Cr_span_af3c9<u16, *const u16>),
    pub HandleBinary: unsafe fn(*mut ParserHandler, __Cr_span_af3c9<u8, *const u8>),
    pub HandleDouble: unsafe fn(*mut ParserHandler, f64),
    pub HandleInt32: unsafe fn(*mut ParserHandler, i32),
    pub HandleBool: unsafe fn(*mut ParserHandler, bool),
    pub HandleNull: unsafe fn(*mut ParserHandler),
    pub HandleError: unsafe fn(*mut ParserHandler, Status),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserHandler {
    pub vptr: *const rt::Table,
}

pub static ParserHandler_VTABLE: rt::Const<(rt::VTable<ParserHandler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParserHandler_vtable {
        destroy: ParserHandler::dtor,
        delete: |p0| unsafe {
            ParserHandler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        HandleMapBegin: |p0| rt::pure_virtual(),
        HandleMapEnd: |p0| rt::pure_virtual(),
        HandleArrayBegin: |p0| rt::pure_virtual(),
        HandleArrayEnd: |p0| rt::pure_virtual(),
        HandleString8: |p0, p1| rt::pure_virtual(),
        HandleString16: |p0, p1| rt::pure_virtual(),
        HandleBinary: |p0, p1| rt::pure_virtual(),
        HandleDouble: |p0, p1| rt::pure_virtual(),
        HandleInt32: |p0, p1| rt::pure_virtual(),
        HandleBool: |p0, p1| rt::pure_virtual(),
        HandleNull: |p0| rt::pure_virtual(),
        HandleError: |p0, p1| rt::pure_virtual(),
    },
},));

impl ParserHandler {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const ParserHandler_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}
