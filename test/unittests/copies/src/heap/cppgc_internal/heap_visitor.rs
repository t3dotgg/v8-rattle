// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-visitor.h

use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::RememberedSetExtractor;
use crate::test_::unittests::heap::cppgc::workloads_unittest::ObjectSizeCounter;
use rt::{Place as _, Ptr, Text as _};

impl HeapVisitor<RememberedSetExtractor> {
    #[inline]
    pub unsafe fn visit_normal_page_impl_remembered_set_extractor(&self, page: Ptr<NormalPage>) -> bool {
        self.to_derived().visit_normal_page(page)
    }

    #[inline]
    pub unsafe fn visit_large_page_impl_remembered_set_extractor(&self, page: Ptr<LargePage>) -> bool {
        self.to_derived().visit_large_page(page)
    }
}

impl HeapVisitor<ObjectSizeCounter> {
    #[inline]
    pub unsafe fn visit_heap_object_header_impl_object_size_counter(&self, header: Ptr<HeapObjectHeader>) -> bool {
        self.to_derived().visit_heap_object_header(header)
    }
}
