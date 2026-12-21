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

pub static SOURCE_LOCATION_IMPL_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/inspector/isolate-data.cc".as_ptr()), _m_function_name: Ptr::new(c"std::optional<int> v8::internal::InspectorIsolateData::ConnectSession(int, const v8_inspector::StringView &, std::shared_ptr<v8_inspector::V8Inspector::Channel>, bool, v8_inspector::V8EmbedderState)".as_ptr()), _m_line: 213, _m_column: 7 });

pub static SOURCE_LOCATION_IMPL_2_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../third_party/libc++/src/include/__utility/pair.h".as_ptr()), _m_function_name: Ptr::new(c"std::pair<const int, cppgc::internal::BasicPersistent<v8::internal::DevToolsSession, cppgc::internal::StrongPersistentPolicy>>::pair(piecewise_construct_t, tuple<_Args1...> &, tuple<_Args2...> &, __index_sequence<_I1...>, __index_sequence<_I2...>) [_T1 = const int, _T2 = cppgc::internal::BasicPersistent<v8::internal::DevToolsSession, cppgc::internal::StrongPersistentPolicy>, _Args1 = <int &&>, _Args2 = <>, _I1 = <0UL>, _I2 = <>]".as_ptr()), _m_line: 429, _m_column: 9 });
