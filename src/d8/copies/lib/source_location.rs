// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/source_location

use crate::lib::source_location::source_location_impl;
use rt::{Place as _, Ptr, Text as _};

pub static SOURCE_LOCATION_IMPL_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../src/d8/d8-platforms.cc".as_ptr()), _m_function_name: Ptr::new(c"virtual void v8::PredictablePlatform::PostTaskOnWorkerThreadImpl(TaskPriority, std::unique_ptr<Task>, const SourceLocation &)".as_ptr()), _m_line: 70, _m_column: 11 });

pub static SOURCE_LOCATION_IMPL_7_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../src/d8/d8.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"static void v8::Shell::SetTimeout(const v8::FunctionCallbackInfo<v8::Value> &)".as_ptr(),
    ),
    _m_line: 3991,
    _m_column: 49,
});

pub static SOURCE_LOCATION_IMPL_4_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../src/d8/d8.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"static void v8::Worker::PostMessageOut(const v8::FunctionCallbackInfo<v8::Value> &)".as_ptr(),
    ),
    _m_line: 7110,
    _m_column: 34,
});

pub static SOURCE_LOCATION_IMPL_3_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../src/d8/d8.cc".as_ptr()),
    _m_function_name: Ptr::new(c"virtual void v8::CheckMessageFromWorkerTask::Run()".as_ptr()),
    _m_line: 4363,
    _m_column: 54,
});

pub static SOURCE_LOCATION_IMPL_8_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../src/d8/d8.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::(anonymous namespace)::D8WasmAsyncResolvePromiseCallback(v8::Isolate *, v8::Local<v8::Context>, v8::Local<v8::Promise::Resolver>, v8::Local<v8::Value>, WasmAsyncSuccess)".as_ptr()), _m_line: 1181, _m_column: 49 });

pub static SOURCE_LOCATION_IMPL_2_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../src/d8/d8.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::Worker::ExecuteInThread()".as_ptr()),
    _m_line: 7084,
    _m_column: 24,
});

pub static SOURCE_LOCATION_IMPL_5_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../src/d8/d8.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::Worker::PostMessage(std::unique_ptr<SerializationData>)".as_ptr()),
    _m_line: 6787,
    _m_column: 17,
});

pub static SOURCE_LOCATION_IMPL_6_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../src/d8/d8.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::Worker::Terminate()".as_ptr()),
    _m_line: 6850,
    _m_column: 17,
});
