// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/unmarker.h

use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::{VisitHeapObjectHeader, VisitLargePage, VisitNormalPage};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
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

impl VisitNormalPage for SequentialUnmarker {
    #[inline(always)]
    unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        SequentialUnmarker::visit_normal_page(this, page)
    }
}

impl VisitLargePage for SequentialUnmarker {
    #[inline(always)]
    unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        SequentialUnmarker::visit_large_page(this, page)
    }
}

impl VisitHeapObjectHeader for SequentialUnmarker {
    #[inline(always)]
    unsafe fn visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        SequentialUnmarker::visit_heap_object_header(this, header)
    }
}
