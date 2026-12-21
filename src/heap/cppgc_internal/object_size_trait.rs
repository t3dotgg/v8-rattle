// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-size-trait.cc

use crate::include::cppgc::object_size_trait::BaseObjectSizeTrait;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use rt::{Place as _, Ptr, Text as _};

impl BaseObjectSizeTrait {
    pub unsafe fn get_object_size_for_garbage_collected(object: Ptr<rt::c_void>) -> usize {
        let t = rt::room!(ObjectView<{ AccessMode::Atomic as u8 }>);
        t.construct(HeapObjectHeader::from_object(object));
        t.size()
    }

    pub unsafe fn get_object_size_for_garbage_collected_mixin(address: Ptr<rt::c_void>) -> usize {
        // `address` is guaranteed to be on a normal page because large object mixins
        // are not supported.
        let header =
            BasePage::from_payload(address).object_header_from_inner_address::<{ AccessMode::Atomic as u8 }>(address);
        // DCHECK(!header.is_large_object<AccessMode::Atomic>());
        header.object_size::<{ AccessMode::Atomic as u8 }>()
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/object_size_trait.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
