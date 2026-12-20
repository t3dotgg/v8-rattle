// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-value-utils.cc

use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{Isolate, Isolate_DisallowJavascriptExecutionScope};
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::Name;
use crate::include::v8_value::Value;

pub unsafe fn createDataProperty_Local_Object(
    context: Local<Context>,
    object: Local<Object>,
    key: Local<Name>,
    value: Local<Value>,
) -> Maybe<bool> {
    let isolate = Isolate::GetCurrent();
    rt::local!(tryCatch, TryCatch);
    TryCatch::ctor(tryCatch, isolate);
    let _tryCatch = rt::guard(tryCatch);
    rt::local!(throwJs, Isolate_DisallowJavascriptExecutionScope);
    Isolate_DisallowJavascriptExecutionScope::ctor(
        throwJs,
        isolate,
        Isolate_DisallowJavascriptExecutionScope::THROW_ON_FAILURE,
    );
    let _throwJs = rt::guard(throwJs);
    Object::CreateDataProperty_Local_Name(Local::<Object>::op_arrow(&raw const object), context, key, value)
}

pub unsafe fn createDataProperty(
    context: Local<Context>,
    array: Local<Array>,
    index: i32,
    value: Local<Value>,
) -> Maybe<bool> {
    let isolate = Isolate::GetCurrent();
    rt::local!(tryCatch, TryCatch);
    TryCatch::ctor(tryCatch, isolate);
    let _tryCatch = rt::guard(tryCatch);
    rt::local!(throwJs, Isolate_DisallowJavascriptExecutionScope);
    Isolate_DisallowJavascriptExecutionScope::ctor(
        throwJs,
        isolate,
        Isolate_DisallowJavascriptExecutionScope::THROW_ON_FAILURE,
    );
    let _throwJs = rt::guard(throwJs);
    Object::CreateDataProperty(Local::<Array>::op_arrow(&raw const array) as *mut Object, context, index as u32, value)
}
