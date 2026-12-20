// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/unmarker.h

use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_visitor::{HeapVisitor, VisitHeapObjectHeader, VisitLargePage, VisitNormalPage};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequentialUnmarker {
    pub _empty: u8,
}

impl SequentialUnmarker {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut RawHeap) {
        HeapVisitor::<Self>::traverse(this as *mut HeapVisitor<Self>, heap);
    }

    #[inline]
    pub unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        BasePage::reset_marked_bytes(page as *mut BasePage, 0);
        false
    }

    #[inline]
    pub unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        BasePage::reset_marked_bytes(page as *mut BasePage, 0);
        false
    }

    #[inline]
    pub unsafe fn visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        if HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header) {
            HeapObjectHeader::unmark::<{ AccessMode::NonAtomic as u8 }>(header);
        }
        true
    }
}

rt::forward!(SequentialUnmarker as VisitNormalPage: visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool = Self::visit_normal_page);
rt::forward!(SequentialUnmarker as VisitLargePage: visit_large_page(this: *mut Self, page: *mut LargePage) -> bool = Self::visit_large_page);
rt::forward!(SequentialUnmarker as VisitHeapObjectHeader: visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool = Self::visit_heap_object_header);
