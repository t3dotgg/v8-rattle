// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-view.h

use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::LargePage;
use crate::src::heap::cppgc_internal::object_view::ObjectView_0;

impl ObjectView_0 {
    #[inline(always)]
    pub unsafe fn End(this: *const Self) -> *const u8 {
        if (*this).is_large_object_ {
            LargePage::PayloadEnd_const(LargePage::internal_From_BasePage_ptr_61197((*this).base_page_))
        } else {
            HeapObjectHeader::ObjectEnd_0((*this).header_)
        }
    }
}
