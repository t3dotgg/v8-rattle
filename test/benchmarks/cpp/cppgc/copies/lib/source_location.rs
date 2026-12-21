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

pub static SOURCE_LOCATION_IMPL_3_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/benchmarks/cpp/cppgc/binary-trees_perf.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void (anonymous namespace)::Trees(cppgc::AllocationHandle &, size_t)".as_ptr()),
    _m_line: 72,
    _m_column: 7,
});

pub static SOURCE_LOCATION_IMPL_2_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/benchmarks/cpp/cppgc/trace_perf.cc".as_ptr()), _m_function_name: Ptr::new(c"virtual void cppgc::internal::(anonymous namespace)::Trace_Dynamic_Benchmark::BenchmarkCase(benchmark::State &)".as_ptr()), _m_line: 75, _m_column: 29 });

pub static SOURCE_LOCATION_IMPL_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/benchmarks/cpp/cppgc/trace_perf.cc".as_ptr()), _m_function_name: Ptr::new(c"virtual void cppgc::internal::(anonymous namespace)::Trace_Static_Benchmark::BenchmarkCase(benchmark::State &)".as_ptr()), _m_line: 64, _m_column: 29 });
