// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/message.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::map::JsonObject;
use crate::lib::string::basic_string;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message::{
    BaseJsonAccessor, DocumentSymbolParams, DocumentSymbolRequest_VTABLE, DocumentSymbolResponse,
    DocumentSymbolResponse_VTABLE, GotoDefinitionRequest_VTABLE, GotoDefinitionResponse_VTABLE, InitializeParams,
    InitializeRequest_VTABLE, InitializeResponse_VTABLE, InitializeResult, Location, Message,
    PublishDiagnosticsNotification_VTABLE, PublishDiagnosticsParams, RegistrationParams, RegistrationRequest_VTABLE,
    Request, Request_bool_VTABLE, Response, TextDocumentPositionParams,
};

impl BaseJsonAccessor {
    #[inline]
    pub unsafe fn GetObject_InitializeParams(
        ret: *mut InitializeParams,
        this: *mut Self,
        property: *const basic_string<i8>,
    ) {
        *ret = InitializeParams::new(Self::GetObjectProperty(this, property));
    }
}

impl Request<TextDocumentPositionParams> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        Message::op_assign(this as *mut Message, p1 as *mut Message);
        this
    }

    #[inline]
    pub unsafe fn ls_ctor_8cb69(this: *mut Self) {
        Message::ctor(this as *mut Message);
        (*this).base.base.vptr = &raw const GotoDefinitionRequest_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Request<PublishDiagnosticsParams> {
    #[inline]
    pub unsafe fn ls_ctor_JsonValue_6bad8(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), value);
            Message::ctor_JsonValue(this as *mut Message, t_1.live());
        }
        (*this).base.base.vptr = &raw const PublishDiagnosticsNotification_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Request<RegistrationParams> {
    #[inline]
    pub unsafe fn ls_ctor_JsonValue_768d9(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), value);
            Message::ctor_JsonValue(this as *mut Message, t_1.live());
        }
        (*this).base.base.vptr = &raw const RegistrationRequest_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Request<bool> {
    #[inline]
    pub unsafe fn ls_ctor_9932e(this: *mut Self) {
        Message::ctor(this as *mut Message);
        (*this).base.base.vptr = &raw const Request_bool_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Request<DocumentSymbolParams> {
    #[inline]
    pub unsafe fn ls_ctor_82f66(this: *mut Self) {
        Message::ctor(this as *mut Message);
        (*this).base.base.vptr = &raw const DocumentSymbolRequest_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Request<InitializeParams> {
    #[inline]
    pub unsafe fn ls_ctor_e7686(this: *mut Self) {
        Message::ctor(this as *mut Message);
        (*this).base.base.vptr = &raw const InitializeRequest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ls_params_0291b(ret: *mut InitializeParams, this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"params".as_ptr(), rt::zeroed!(allocator<i8>));
            BaseJsonAccessor::GetObject_InitializeParams(ret, this as *mut BaseJsonAccessor, t_1.live());
        }
    }
}

impl Response<InitializeResult> {
    #[inline]
    pub unsafe fn ls_ctor_JsonValue_71776(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), value);
            Message::ctor_JsonValue(this as *mut Message, t_1.live());
        }
        (*this).base.base.vptr = &raw const InitializeResponse_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Response<Location> {
    #[inline]
    pub unsafe fn ls_ctor_JsonValue_a67cd(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), value);
            Message::ctor_JsonValue(this as *mut Message, t_1.live());
        }
        (*this).base.base.vptr = &raw const GotoDefinitionResponse_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl DocumentSymbolResponse {
    #[inline]
    pub unsafe fn ctor_JsonValue(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), value);
            Message::ctor_JsonValue(this as *mut Message, t_1.live());
        }
        (*this).base.base.vptr = &raw const DocumentSymbolResponse_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::ToNumber(JsonObject::__Cr_at_i8_array_ref_const_1162_4b537::<3>(
            Message::object_const(this as *const Message),
            c"id".as_ptr() as *const [i8; 3],
        )))
    }
}
