// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-view.h

use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_page::LargePage;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use rt::{Place as _, Ptr, Text as _};

impl ObjectView<{ AccessMode::NonAtomic as u8 }> {
    #[inline(always)]
    pub unsafe fn end(&self) -> Ptr<u8> {
        if self.is_large_object { LargePage::from(self.base_page).payload_end() } else { self.header.object_end() }
    }
}
