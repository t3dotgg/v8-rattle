// Copyright 2014 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/cctest/print-extension.cc, test/cctest/print-extension.h

use crate::include::v8_data::Data;
use crate::include::v8_extension::Extension;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::side_effect_type;
use crate::include::v8_primitive::{String_, String__Utf8Value};
use crate::include::v8_template::{FunctionTemplate, Signature, constructor_behavior};
use crate::include::v8_value::Value;

impl PrintExtension {
    pub unsafe fn GetNativeFunctionTemplate(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local<String_>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::New(
            isolate,
            Some(Self::Print),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )
    }

    pub unsafe fn Print(info: *const FunctionCallbackInfo<Value>) {
        let mut i: i32 = 0;
        while i < FunctionCallbackInfo::<Value>::Length(info) {
            {
                if i != 0 {
                    rt::printf(c" ".as_ptr(), rt::va!());
                }
                let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)));
                rt::local!(str_, String__Utf8Value);
                String__Utf8Value::ctor(
                    str_,
                    FunctionCallbackInfo::<Value>::GetIsolate::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info),
                    FunctionCallbackInfo::<Value>::op_index::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info, i),
                );
                let _str = rt::guard(str_);
                if String__Utf8Value::op_deref(str_).is_null() {
                    return;
                }
                rt::printf(c"%s".as_ptr(), rt::va!(String__Utf8Value::op_deref(str_)));
            }
            i = i.wrapping_add(1);
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintExtension {
    pub base: Extension,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintExtension_vtable {
    pub destroy: unsafe fn(*mut PrintExtension),
    pub delete: unsafe fn(*mut PrintExtension),
    pub GetNativeFunctionTemplate: unsafe fn(*mut PrintExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

pub static PrintExtension_VTABLE: rt::Const<(rt::VTable<PrintExtension_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrintExtension_vtable {
        destroy: PrintExtension::dtor,
        delete: |p0| unsafe {
            PrintExtension::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetNativeFunctionTemplate: |p0, p1, p2| unsafe {
            PrintExtension::GetNativeFunctionTemplate(p0, p1, rt::same_bytes(p2))
        },
    },
},));

impl PrintExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Extension::dtor(this as *mut Extension); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Extension::ctor(
            this as *mut Extension,
            c"v8/print".as_ptr(),
            c"native function print();".as_ptr(),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).base.vptr = &raw const PrintExtension_VTABLE.0.0.slots as *const rt::Table;
    }
}
