// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/message.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message::{
    BaseJsonAccessor, DocumentSymbolRequest, DocumentSymbolRequest_VTABLE, DocumentSymbolResponse,
    DocumentSymbolResponse_VTABLE, GotoDefinitionRequest, GotoDefinitionRequest_VTABLE, GotoDefinitionResponse,
    GotoDefinitionResponse_VTABLE, InitializeParams, InitializeRequest, InitializeRequest_VTABLE, InitializeResponse,
    InitializeResponse_VTABLE, Message, PublishDiagnosticsNotification, PublishDiagnosticsNotification_VTABLE,
    RegistrationRequest, RegistrationRequest_VTABLE, Request_bool, Request_bool_VTABLE,
};

impl BaseJsonAccessor {
    #[inline]
    pub unsafe fn GetObject_InitializeParams(ret: *mut InitializeParams, this: *mut Self, property: *const string) {
        *ret = InitializeParams::new(Self::GetObjectProperty(this, property));
    }
}

impl GotoDefinitionRequest {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        Message::op_assign(this as *mut Message, p1 as *mut Message);
        this
    }
}

impl PublishDiagnosticsNotification {
    #[inline]
    pub unsafe fn ctor_JsonValue(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), value);
            Message::ctor_JsonValue(this as *mut Message, t_1.live());
        }
        (*this).base.base.vptr = &raw const PublishDiagnosticsNotification_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl RegistrationRequest {
    #[inline]
    pub unsafe fn ctor_JsonValue(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), value);
            Message::ctor_JsonValue(this as *mut Message, t_1.live());
        }
        (*this).base.base.vptr = &raw const RegistrationRequest_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Request_bool {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Message::ctor(this as *mut Message);
        (*this).base.base.vptr = &raw const Request_bool_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl DocumentSymbolRequest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Message::ctor(this as *mut Message);
        (*this).base.base.vptr = &raw const DocumentSymbolRequest_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl InitializeRequest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Message::ctor(this as *mut Message);
        (*this).base.base.vptr = &raw const InitializeRequest_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl GotoDefinitionRequest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Message::ctor(this as *mut Message);
        (*this).base.base.vptr = &raw const GotoDefinitionRequest_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl DocumentSymbolRequest {
    #[inline]
    pub unsafe fn set_id(this: *mut Self, n: i32) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From(t_1.p(), n as f64);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_47bde(Message::object(this as *mut Message), {
                    string::ctor_0(t_3.p(), c"id".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                }),
                a_2,
            );
        }
    }
}

impl InitializeRequest {
    #[inline]
    pub unsafe fn set_id(this: *mut Self, n: i32) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From(t_1.p(), n as f64);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_47bde(Message::object(this as *mut Message), {
                    string::ctor_0(t_3.p(), c"id".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                }),
                a_2,
            );
        }
    }
}

impl GotoDefinitionRequest {
    #[inline]
    pub unsafe fn set_id(this: *mut Self, n: i32) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From(t_1.p(), n as f64);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_47bde(Message::object(this as *mut Message), {
                    string::ctor_0(t_3.p(), c"id".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                }),
                a_2,
            );
        }
    }
}

impl Request_bool {
    #[inline]
    pub unsafe fn set_method(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_47bde(Message::object(this as *mut Message), {
                    string::ctor_0(t_3.p(), c"method".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                }),
                a_2,
            );
        }
    }
}

impl DocumentSymbolRequest {
    #[inline]
    pub unsafe fn set_method(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_47bde(Message::object(this as *mut Message), {
                    string::ctor_0(t_3.p(), c"method".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                }),
                a_2,
            );
        }
    }
}

impl InitializeRequest {
    #[inline]
    pub unsafe fn set_method(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_47bde(Message::object(this as *mut Message), {
                    string::ctor_0(t_3.p(), c"method".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                }),
                a_2,
            );
        }
    }
}

impl PublishDiagnosticsNotification {
    #[inline]
    pub unsafe fn method(this: *const Self) -> *const string {
        JsonValue::ToString(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_18b18(
            Message::object_const(this as *const Message),
            c"method".as_ptr() as *const [i8; 7],
        ))
    }
}

impl RegistrationRequest {
    #[inline]
    pub unsafe fn method(this: *const Self) -> *const string {
        JsonValue::ToString(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_18b18(
            Message::object_const(this as *const Message),
            c"method".as_ptr() as *const [i8; 7],
        ))
    }
}

impl GotoDefinitionRequest {
    #[inline]
    pub unsafe fn set_method(this: *mut Self, str_: *const string) {
        {
            rt::temp!(t_1, JsonValue);
            rt::temp!(t_3, string);
            JsonValue::From_string_ref(t_1.p(), str_);
            let a_2 = t_1.live();
            JsonValue::op_assign(
                JsonObject::__Cr_op_index_string_ref_47bde(Message::object(this as *mut Message), {
                    string::ctor_0(t_3.p(), c"method".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                }),
                a_2,
            );
        }
    }
}

impl InitializeRequest {
    #[inline]
    pub unsafe fn params(ret: *mut InitializeParams, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"params".as_ptr(), rt::zeroed!(allocator_i8));
            BaseJsonAccessor::GetObject_InitializeParams(ret, this as *mut BaseJsonAccessor, t_1.live());
        }
    }
}

impl InitializeResponse {
    #[inline]
    pub unsafe fn ctor_JsonValue(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), value);
            Message::ctor_JsonValue(this as *mut Message, t_1.live());
        }
        (*this).base.base.vptr = &raw const InitializeResponse_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl GotoDefinitionResponse {
    #[inline]
    pub unsafe fn ctor_JsonValue(this: *mut Self, value: *mut JsonValue) {
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), value);
            Message::ctor_JsonValue(this as *mut Message, t_1.live());
        }
        (*this).base.base.vptr = &raw const GotoDefinitionResponse_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl InitializeResponse {
    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::ToNumber(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_2dcd4(
            Message::object_const(this as *const Message),
            c"id".as_ptr() as *const [i8; 3],
        )))
    }
}

impl GotoDefinitionResponse {
    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 {
        rt::f64_to_i32(JsonValue::ToNumber(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_2dcd4(
            Message::object_const(this as *const Message),
            c"id".as_ptr() as *const [i8; 3],
        )))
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
        rt::f64_to_i32(JsonValue::ToNumber(JsonObject::__Cr_at_i8_array_ref_0_i8_array_ref_const_1162_2dcd4(
            Message::object_const(this as *const Message),
            c"id".as_ptr() as *const [i8; 3],
        )))
    }
}
