// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/unmarker.h

use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor_SequentialUnmarker;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequentialUnmarker {
    pub _empty: u8,
}

impl SequentialUnmarker {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut RawHeap) {
        HeapVisitor_SequentialUnmarker::Traverse(this as *mut HeapVisitor_SequentialUnmarker, heap);
    }

    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, page: *mut NormalPage) -> bool {
        BasePage::ResetMarkedBytes(page as *mut BasePage, 0);
        false
    }

    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, page: *mut LargePage) -> bool {
        BasePage::ResetMarkedBytes(page as *mut BasePage, 0);
        false
    }

    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        if HeapObjectHeader::IsMarked_0(header) {
            HeapObjectHeader::Unmark_0(header);
        }
        true
    }
}
