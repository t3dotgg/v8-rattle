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
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::{String, Utf8Value};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Signature};
use crate::include::v8_value::Value;
use crate::lib::memory::Delete;
use crate::src::base::lazy_instance::Construct;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintExtension {
    pub base: Extension,
}

impl PrintExtension {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PrintExtensionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Extension::destroy(this as *mut Extension); }
}

rt::forward!(PrintExtension as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PrintExtension {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Extension::construct(
            this as *mut Extension,
            c"v8/print".as_ptr(),
            c"native function print();".as_ptr(),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).base.vptr = rt::table!(PRINT_EXTENSION_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintExtensionVtable {
    pub destroy: unsafe fn(*mut PrintExtension),
    pub delete: unsafe fn(*mut PrintExtension),
    pub get_native_function_template: unsafe fn(*mut PrintExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

pub static PRINT_EXTENSION_VTABLE: rt::Const<(rt::VTable<PrintExtensionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrintExtensionVtable {
        destroy: PrintExtension::destroy,
        delete: |p0| unsafe {
            PrintExtension::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_native_function_template: |p0, p1, p2| unsafe {
            PrintExtension::get_native_function_template(p0, p1, rt::same_bytes(p2))
        },
    },
},));

rt::forward!(PrintExtension as Construct: construct(this: *mut Self) = Self::construct);

impl PrintExtension {
    pub unsafe fn get_native_function_template(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::make(
            isolate,
            Some(Self::print),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )
    }

    pub unsafe fn print(info: *const FunctionCallbackInfo<Value>) {
        let mut i: i32 = 0;
        while i < FunctionCallbackInfo::<Value>::length(info) {
            {
                if i != 0 {
                    rt::printf(c" ".as_ptr(), rt::va!());
                }
                let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
                rt::object!(
                    str_ = Utf8Value::construct(
                        FunctionCallbackInfo::<Value>::get_isolate(info),
                        FunctionCallbackInfo::<Value>::index(info, i)
                    )
                );
                if Utf8Value::deref_mut(str_).is_null() {
                    return;
                }
                rt::printf(c"%s".as_ptr(), rt::va!(Utf8Value::deref_mut(str_)));
            }
            i += 1;
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
    }
}
