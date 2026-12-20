// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/message.h

use crate::lib::map::JsonObject;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message::{
    DOCUMENT_SYMBOL_RESPONSE_VTABLE, DocumentSymbolRequest, DocumentSymbolResponse, GotoDefinitionRequest,
    GotoDefinitionResponse, InitializeRequest, InitializeResponse, Message, PublishDiagnosticsNotification,
    REQUEST_BOOL_VTABLE, REQUEST_DOCUMENT_SYMBOL_PARAMS_VTABLE, REQUEST_INITIALIZE_PARAMS_VTABLE,
    REQUEST_PUBLISH_DIAGNOSTICS_PARAMS_VTABLE, REQUEST_REGISTRATION_PARAMS_VTABLE,
    REQUEST_TEXT_DOCUMENT_POSITION_PARAMS_VTABLE, RESPONSE_INITIALIZE_RESULT_VTABLE, RESPONSE_LOCATION_VTABLE,
    RegistrationRequest, Request,
};

impl GotoDefinitionRequest {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        Message::assign_move(this as *mut Message, other as *mut Message);
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = rt::table!(REQUEST_TEXT_DOCUMENT_POSITION_PARAMS_VTABLE);
    }
}

impl PublishDiagnosticsNotification {
    #[inline]
    pub unsafe fn new(value: *mut JsonValue) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: std::marker::PhantomData };
        Message::construct_with_value(&raw mut this as *mut Message, &mut rt::scoped(JsonValue::new_move(value)).0);
        this.base.base.vptr = rt::table!(REQUEST_PUBLISH_DIAGNOSTICS_PARAMS_VTABLE);
        this
    }
}

impl RegistrationRequest {
    #[inline]
    pub unsafe fn new(value: *mut JsonValue) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: std::marker::PhantomData };
        Message::construct_with_value(&raw mut this as *mut Message, &mut rt::scoped(JsonValue::new_move(value)).0);
        this.base.base.vptr = rt::table!(REQUEST_REGISTRATION_PARAMS_VTABLE);
        this
    }
}

impl Request<bool> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = rt::table!(REQUEST_BOOL_VTABLE);
    }
}

impl DocumentSymbolRequest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = rt::table!(REQUEST_DOCUMENT_SYMBOL_PARAMS_VTABLE);
    }
}

impl InitializeRequest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Message::construct(this as *mut Message);
        (*this).base.base.vptr = rt::table!(REQUEST_INITIALIZE_PARAMS_VTABLE);
    }
}

impl InitializeResponse {
    #[inline]
    pub unsafe fn new(value: *mut JsonValue) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: std::marker::PhantomData };
        Message::construct_with_value(&raw mut this as *mut Message, &mut rt::scoped(JsonValue::new_move(value)).0);
        this.base.base.vptr = rt::table!(RESPONSE_INITIALIZE_RESULT_VTABLE);
        this
    }
}

impl GotoDefinitionResponse {
    #[inline]
    pub unsafe fn new(value: *mut JsonValue) -> Self {
        let mut this = Self { base: rt::room!(Message), _of: std::marker::PhantomData };
        Message::construct_with_value(&raw mut this as *mut Message, &mut rt::scoped(JsonValue::new_move(value)).0);
        this.base.base.vptr = rt::table!(RESPONSE_LOCATION_VTABLE);
        this
    }
}

impl DocumentSymbolResponse {
    #[inline]
    pub unsafe fn new(value: *mut JsonValue) -> Self {
        let mut this = Self { base: rt::room!(Message) };
        Message::construct_with_value(&raw mut this as *mut Message, &mut rt::scoped(JsonValue::new_move(value)).0);
        this.base.base.vptr = rt::table!(DOCUMENT_SYMBOL_RESPONSE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::to_number(JsonObject::at_i8::<3>(
            Message::object(this as *const Message),
            rt::literal(b"id\0"),
        )))
    }
}
