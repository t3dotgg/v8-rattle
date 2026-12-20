// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/gc-info-table.cc, src/heap/cppgc-internal/gc-info-table.h

use crate::include::cppgc::internal::gc_info::{GCInfo, GCInfoTableSection};
use crate::include::v8_platform::PageAllocator;

impl GlobalGCInfoTable {
    /// Sets up the table with the provided `page_allocator`. Will use an internal
    /// allocator in case no PageAllocator is provided. May be called multiple
    /// times with the same `page_allocator` argument.
    pub unsafe fn Initialize(page_allocator: *mut PageAllocator) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalGCInfoTable {
    pub _empty: u8,
}

impl GlobalGCInfoTable {
    #[inline]
    pub unsafe fn GCInfoFromIndex(index: u16) -> *const GCInfo { GCInfoTableSection::GCInfoFromIndex(index) }
}
