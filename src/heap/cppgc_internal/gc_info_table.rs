// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/gc-info-table.cc, src/heap/cppgc-internal/gc-info-table.h

use crate::include::cppgc::internal::gc_info::GCInfo;
use crate::include::v8_platform::PageAllocator;
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::gc_info::GCInfoTableSection;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalGCInfoTable {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl GlobalGCInfoTable {
    #[inline]
    pub unsafe fn gc_info_from_index(index: u16) -> Ptr<GCInfo> { GCInfoTableSection::gc_info_from_index(index) }

    /// Sets up the table with the provided `page_allocator`. Will use an internal
    /// allocator in case no PageAllocator is provided. May be called multiple
    /// times with the same `page_allocator` argument.
    pub unsafe fn initialize(page_allocator: Ptr<PageAllocator>) {}
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/gc_info_table.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
