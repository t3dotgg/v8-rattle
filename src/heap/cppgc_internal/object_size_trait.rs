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

impl BaseObjectSizeTrait {
    pub unsafe fn get_object_size_for_garbage_collected(object: *const rt::c_void) -> usize {
        let mut t = rt::room!(ObjectView<{ AccessMode::Atomic as u8 }>);
        ObjectView::construct(&raw mut t, HeapObjectHeader::from_object(object));
        ObjectView::size(&raw mut t)
    }

    pub unsafe fn get_object_size_for_garbage_collected_mixin(address: *const rt::c_void) -> usize {
        // `address` is guaranteed to be on a normal page because large object mixins
        // are not supported.
        let header = BasePage::object_header_from_inner_address::<{ AccessMode::Atomic as u8 }>(
            BasePage::from_payload(address),
            address,
        );
        // DCHECK(!header.is_large_object<AccessMode::Atomic>());
        HeapObjectHeader::object_size::<{ AccessMode::Atomic as u8 }>(header)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/object_size_trait.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
