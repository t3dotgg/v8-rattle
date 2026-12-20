// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/parser_handler.h

use std::ptr;
use crate::lib::memory::Delete;
use crate::lib::span::span;
use crate::third_party::inspector_protocol::crdtp::status::Status;

/// Handler interface for parser events emitted by a streaming parser.
/// See cbor::new_cbor_encoder, cbor::parse_cbor, json::new_json_encoder,
/// json::parse_json.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserHandler {
    pub vptr: *const rt::Table,
}

impl ParserHandler {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(PARSER_HANDLER_VTABLE) } }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ParserHandlerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn handle_map_begin(this: *mut Self) {
        ((**(this as *const *const ParserHandlerVtable)).handle_map_begin)(this)
    }

    #[inline(always)]
    pub unsafe fn handle_map_end(this: *mut Self) {
        ((**(this as *const *const ParserHandlerVtable)).handle_map_end)(this)
    }

    #[inline(always)]
    pub unsafe fn handle_array_begin(this: *mut Self) {
        ((**(this as *const *const ParserHandlerVtable)).handle_array_begin)(this)
    }

    #[inline(always)]
    pub unsafe fn handle_array_end(this: *mut Self) {
        ((**(this as *const *const ParserHandlerVtable)).handle_array_end)(this)
    }

    #[inline(always)]
    pub unsafe fn handle_string8(this: *mut Self, chars: span<u8, *const u8>) {
        ((**(this as *const *const ParserHandlerVtable)).handle_string8)(this, chars)
    }

    #[inline(always)]
    pub unsafe fn handle_string16(this: *mut Self, chars: span<u16, *const u16>) {
        ((**(this as *const *const ParserHandlerVtable)).handle_string16)(this, chars)
    }

    #[inline(always)]
    pub unsafe fn handle_binary(this: *mut Self, bytes: span<u8, *const u8>) {
        ((**(this as *const *const ParserHandlerVtable)).handle_binary)(this, bytes)
    }

    #[inline(always)]
    pub unsafe fn handle_double(this: *mut Self, value: f64) {
        ((**(this as *const *const ParserHandlerVtable)).handle_double)(this, value)
    }

    #[inline(always)]
    pub unsafe fn handle_int32(this: *mut Self, value: i32) {
        ((**(this as *const *const ParserHandlerVtable)).handle_int32)(this, value)
    }

    #[inline(always)]
    pub unsafe fn handle_bool(this: *mut Self, value: bool) {
        ((**(this as *const *const ParserHandlerVtable)).handle_bool)(this, value)
    }

    #[inline(always)]
    pub unsafe fn handle_null(this: *mut Self) { ((**(this as *const *const ParserHandlerVtable)).handle_null)(this) }

    /// The parser may send one error even after other events have already
    /// been received. Client code is reponsible to then discard the
    /// already processed events.
    /// |error| must be an eror, as in, |error.is_ok()| can't be true.
    #[inline(always)]
    pub unsafe fn handle_error(this: *mut Self, error: Status) {
        ((**(this as *const *const ParserHandlerVtable)).handle_error)(this, error)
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
    pub handle_string8: unsafe fn(*mut ParserHandler, span<u8, *const u8>),
    pub handle_string16: unsafe fn(*mut ParserHandler, span<u16, *const u16>),
    pub handle_binary: unsafe fn(*mut ParserHandler, span<u8, *const u8>),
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
        destroy: ParserHandler::destroy,
        delete: |p0| unsafe {
            ParserHandler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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

rt::forward!(ParserHandler as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
