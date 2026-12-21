// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/liveness-broker.cc, src/heap/cppgc-internal/liveness-broker.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LivenessBrokerFactory {
    pub _empty: u8,
}

impl LivenessBroker {
    pub unsafe fn is_heap_object_alive_impl(&self, payload: Ptr<rt::c_void>) -> bool {
        HeapObjectHeader::from_object(payload).is_marked::<{ AccessMode::NonAtomic as u8 }>()
    }
}

impl LivenessBrokerFactory {
    pub unsafe fn create() -> LivenessBroker { rt::zeroed!(LivenessBroker) }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/liveness_broker.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
