// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/unmarker.h

use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequentialUnmarker {
    pub _empty: u8,
}

impl SequentialUnmarker {
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<RawHeap>) { self.traverse_raw_heap(heap); }

    #[inline]
    pub unsafe fn visit_normal_page(&self, page: Ptr<NormalPage>) -> bool {
        page.reset_marked_bytes(0);
        false
    }

    #[inline]
    pub unsafe fn visit_large_page(&self, page: Ptr<LargePage>) -> bool {
        page.reset_marked_bytes(0);
        false
    }

    #[inline]
    pub unsafe fn visit_heap_object_header(&self, header: Ptr<HeapObjectHeader>) -> bool {
        if header.is_marked::<{ AccessMode::NonAtomic as u8 }>() {
            header.unmark::<{ AccessMode::NonAtomic as u8 }>();
        }
        true
    }
}

rt::derives!(SequentialUnmarker as HeapVisitor<SequentialUnmarker>);
