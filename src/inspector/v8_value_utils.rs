// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-value-utils.cc

use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{DisallowJavascriptExecutionScope, Isolate, OnFailure};
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::Name;
use crate::include::v8_value::Value;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub unsafe fn create_data_property(
    context: Local<Context>,
    object: Local<Object>,
    key: Local<Name>,
    value: Local<Value>,
) -> Maybe<bool> {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    rt::object!(throw_js = DisallowJavascriptExecutionScope::construct(isolate, OnFailure::THROW_ON_FAILURE));
    object.create_data_property(context, key, value)
}

pub unsafe fn create_data_property_array(
    context: Local<Context>,
    array: Local<Array>,
    index: i32,
    value: Local<Value>,
) -> Maybe<bool> {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    rt::object!(throw_js = DisallowJavascriptExecutionScope::construct(isolate, OnFailure::THROW_ON_FAILURE));
    array.create_data_property_u32(context, index as u32, value)
}
