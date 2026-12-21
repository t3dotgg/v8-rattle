// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/parser_handler.h

use std::ptr;
use crate::lib::span::span;
use crate::third_party::inspector_protocol::crdtp::status::Status;
use rt::{Place as _, Ptr, Text as _};

/// Handler interface for parser events emitted by a streaming parser.
/// See cbor::new_cbor_encoder, cbor::parse_cbor, json::new_json_encoder,
/// json::parse_json.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserHandler {
    pub vptr: Ptr<rt::Table>,
}

impl ParserHandler {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(PARSER_HANDLER_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ParserHandlerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn handle_map_begin(&self) {
        ((*self.p().cast::<Ptr<ParserHandlerVtable>>()).handle_map_begin)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn handle_map_end(&self) {
        ((*self.p().cast::<Ptr<ParserHandlerVtable>>()).handle_map_end)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn handle_array_begin(&self) {
        ((*self.p().cast::<Ptr<ParserHandlerVtable>>()).handle_array_begin)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn handle_array_end(&self) {
        ((*self.p().cast::<Ptr<ParserHandlerVtable>>()).handle_array_end)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn handle_string8(&self, chars: span<u8>) {
        ((*self.p().cast::<Ptr<ParserHandlerVtable>>()).handle_string8)(self.p().raw(), chars)
    }

    #[inline(always)]
    pub unsafe fn handle_string16(&self, chars: span<u16>) {
        ((*self.p().cast::<Ptr<ParserHandlerVtable>>()).handle_string16)(self.p().raw(), chars)
    }

    #[inline(always)]
    pub unsafe fn handle_binary(&self, bytes: span<u8>) {
        ((*self.p().cast::<Ptr<ParserHandlerVtable>>()).handle_binary)(self.p().raw(), bytes)
    }

    #[inline(always)]
    pub unsafe fn handle_double(&self, value: f64) {
        ((*self.p().cast::<Ptr<ParserHandlerVtable>>()).handle_double)(self.p().raw(), value)
    }

    #[inline(always)]
    pub unsafe fn handle_int32(&self, value: i32) {
        ((*self.p().cast::<Ptr<ParserHandlerVtable>>()).handle_int32)(self.p().raw(), value)
    }

    #[inline(always)]
    pub unsafe fn handle_bool(&self, value: bool) {
        ((*self.p().cast::<Ptr<ParserHandlerVtable>>()).handle_bool)(self.p().raw(), value)
    }

    #[inline(always)]
    pub unsafe fn handle_null(&self) { ((*self.p().cast::<Ptr<ParserHandlerVtable>>()).handle_null)(self.p().raw()) }

    /// The parser may send one error even after other events have already
    /// been received. Client code is reponsible to then discard the
    /// already processed events.
    /// |error| must be an eror, as in, |error.is_ok()| can't be true.
    #[inline(always)]
    pub unsafe fn handle_error(&self, error: Status) {
        ((*self.p().cast::<Ptr<ParserHandlerVtable>>()).handle_error)(self.p().raw(), error)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserHandlerVtable {
    pub destroy: unsafe fn(*mut ParserHandler),
    pub delete: unsafe fn(*mut ParserHandler),
    pub handle_map_begin: unsafe fn(*mut ParserHandler),
    pub handle_map_end: unsafe fn(*mut ParserHandler),
    pub handle_array_begin: unsafe fn(*mut ParserHandler),
    pub handle_array_end: unsafe fn(*mut ParserHandler),
    pub handle_string8: unsafe fn(*mut ParserHandler, span<u8>),
    pub handle_string16: unsafe fn(*mut ParserHandler, span<u16>),
    pub handle_binary: unsafe fn(*mut ParserHandler, span<u8>),
    pub handle_double: unsafe fn(*mut ParserHandler, f64),
    pub handle_int32: unsafe fn(*mut ParserHandler, i32),
    pub handle_bool: unsafe fn(*mut ParserHandler, bool),
    pub handle_null: unsafe fn(*mut ParserHandler),
    pub handle_error: unsafe fn(*mut ParserHandler, Status),
}

pub static PARSER_HANDLER_VTABLE: rt::Const<(rt::VTable<ParserHandlerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParserHandlerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        handle_map_begin: |p0| rt::pure_virtual(),
        handle_map_end: |p0| rt::pure_virtual(),
        handle_array_begin: |p0| rt::pure_virtual(),
        handle_array_end: |p0| rt::pure_virtual(),
        handle_string8: |p0, p1| rt::pure_virtual(),
        handle_string16: |p0, p1| rt::pure_virtual(),
        handle_binary: |p0, p1| rt::pure_virtual(),
        handle_double: |p0, p1| rt::pure_virtual(),
        handle_int32: |p0, p1| rt::pure_virtual(),
        handle_bool: |p0, p1| rt::pure_virtual(),
        handle_null: |p0| rt::pure_virtual(),
        handle_error: |p0, p1| rt::pure_virtual(),
    },
},));
