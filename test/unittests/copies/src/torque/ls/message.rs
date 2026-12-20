// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/message.h

use crate::lib::map::MapJsonValue;
use crate::lib::memory::allocator;
use crate::lib::string::basic_string;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message::{
    BaseJsonAccessor, DocumentSymbolParams, InitializeParams, InitializeResult, Location, Message,
    PublishDiagnosticsParams, REQUEST_BOOL_VTABLE, REQUEST_DOCUMENT_SYMBOL_PARAMS_VTABLE,
    REQUEST_INITIALIZE_PARAMS_VTABLE, REQUEST_PUBLISH_DIAGNOSTICS_PARAMS_VTABLE, REQUEST_REGISTRATION_PARAMS_VTABLE,
    REQUEST_TEXT_DOCUMENT_POSITION_PARAMS_VTABLE, RESPONSE_ARRAY_RESULT_VTABLE, RESPONSE_INITIALIZE_RESULT_VTABLE,
    RESPONSE_LOCATION_VTABLE, RegistrationParams, RequestVtable, Response, ResponseArrayResult,
    TextDocumentPositionParams,
};

impl RequestVtable<TextDocumentPositionParams> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        Message::assign_move(this as *mut Message, p1 as *mut Message);
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = &raw const REQUEST_TEXT_DOCUMENT_POSITION_PARAMS_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl RequestVtable<PublishDiagnosticsParams> {
    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t, JsonValue);
            JsonValue::construct_move(t.p(), value);
            Message::construct_with_value(this as *mut Message, t.live());
        }
        (*this).base.base.vptr = &raw const REQUEST_PUBLISH_DIAGNOSTICS_PARAMS_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl RequestVtable<RegistrationParams> {
    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t, JsonValue);
            JsonValue::construct_move(t.p(), value);
            Message::construct_with_value(this as *mut Message, t.live());
        }
        (*this).base.base.vptr = &raw const REQUEST_REGISTRATION_PARAMS_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl RequestVtable<bool> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = &raw const REQUEST_BOOL_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl RequestVtable<DocumentSymbolParams> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = &raw const REQUEST_DOCUMENT_SYMBOL_PARAMS_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl RequestVtable<InitializeParams> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = &raw const REQUEST_INITIALIZE_PARAMS_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn params_initialize_params(ret: *mut InitializeParams, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"params".as_ptr(), rt::zeroed!(allocator<i8>));
            BaseJsonAccessor::get_object::<InitializeParams>(ret, this as *mut BaseJsonAccessor, t.live());
        }
    }
}

impl Response<InitializeResult> {
    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t, JsonValue);
            JsonValue::construct_move(t.p(), value);
            Message::construct_with_value(this as *mut Message, t.live());
        }
        (*this).base.base.vptr = &raw const RESPONSE_INITIALIZE_RESULT_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Response<Location> {
    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t, JsonValue);
            JsonValue::construct_move(t.p(), value);
            Message::construct_with_value(this as *mut Message, t.live());
        }
        (*this).base.base.vptr = &raw const RESPONSE_LOCATION_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl ResponseArrayResult {
    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t, JsonValue);
            JsonValue::construct_move(t.p(), value);
            Message::construct_with_value(this as *mut Message, t.live());
        }
        (*this).base.base.vptr = &raw const RESPONSE_ARRAY_RESULT_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::to_number(MapJsonValue::at_i8::<3>(
            Message::object(this as *const Message),
            rt::literal(b"id\0"),
        )))
    }
}
