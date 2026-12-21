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

pub static SOURCE_LOCATION_IMPL_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/unittests/heap/cppgc/test-platform.cc".as_ptr()), _m_function_name: Ptr::new(c"virtual std::unique_ptr<cppgc::JobHandle> cppgc::internal::testing::TestPlatform::PostJob(cppgc::TaskPriority, std::unique_ptr<cppgc::JobTask>)".as_ptr()), _m_line: 23, _m_column: 24 });
