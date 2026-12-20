// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-value-utils.cc

use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{Isolate, Isolate_DisallowJavascriptExecutionScope};
use crate::include::v8_local_handle::{Local_Array, Local_Context, Local_Name, Local_Object, Local_Value};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_object::Object;

pub unsafe fn createDataProperty_Local_Object(
    context: Local_Context,
    object: Local_Object,
    key: Local_Name,
    value: Local_Value,
) -> Maybe_bool {
    let isolate = Isolate::GetCurrent();
    let mut tryCatch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut tryCatch, isolate);
    let _tryCatch = rt::guard(&raw mut tryCatch);
    let mut throwJs = rt::room!(Isolate_DisallowJavascriptExecutionScope);
    Isolate_DisallowJavascriptExecutionScope::ctor(
        &raw mut throwJs,
        isolate,
        Isolate_DisallowJavascriptExecutionScope::THROW_ON_FAILURE,
    );
    let _throwJs = rt::guard(&raw mut throwJs);
    Object::CreateDataProperty_Local_Name(Local_Object::op_arrow(&raw const object), context, key, value)
}

pub unsafe fn createDataProperty(
    context: Local_Context,
    array: Local_Array,
    index: i32,
    value: Local_Value,
) -> Maybe_bool {
    let isolate = Isolate::GetCurrent();
    let mut tryCatch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut tryCatch, isolate);
    let _tryCatch = rt::guard(&raw mut tryCatch);
    let mut throwJs = rt::room!(Isolate_DisallowJavascriptExecutionScope);
    Isolate_DisallowJavascriptExecutionScope::ctor(
        &raw mut throwJs,
        isolate,
        Isolate_DisallowJavascriptExecutionScope::THROW_ON_FAILURE,
    );
    let _throwJs = rt::guard(&raw mut throwJs);
    Object::CreateDataProperty(Local_Array::op_arrow(&raw const array) as *mut Object, context, index as u32, value)
}
