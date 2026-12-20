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
// What libv8.so has in another form than lib/source_location.rs, or alone.

use super::*;

pub static SOURCE_LOCATION_IMPL_805_VALUE_2: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/cppgc-internal/gc-info-table.cc".as_ptr(),
    _m_function_name: c"cppgc::internal::GCInfoTable::GCInfoTable(PageAllocator &, FatalOutOfMemoryHandler &)".as_ptr(),
    _m_line: 66,
    _m_column: 17,
});

pub static SOURCE_LOCATION_IMPL_832_VALUE_2: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/cppgc-internal/gc-info-table.cc".as_ptr(),
    _m_function_name: c"void cppgc::internal::GCInfoTable::Resize()".as_ptr(),
    _m_line: 105,
    _m_column: 17,
});
