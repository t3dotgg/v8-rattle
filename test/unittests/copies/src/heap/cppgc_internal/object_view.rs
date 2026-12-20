// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-view.h

use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::LargePage;
use crate::src::heap::cppgc_internal::object_view::ObjectView;

impl ObjectView<{ AccessMode::NonAtomic as u8 }> {
    #[inline(always)]
    pub unsafe fn end(this: *const Self) -> *const u8 {
        if (*this).is_large_object {
            LargePage::payload_end_const(LargePage::from_2((*this).base_page))
        } else {
            HeapObjectHeader::object_end((*this).header)
        }
    }
}
