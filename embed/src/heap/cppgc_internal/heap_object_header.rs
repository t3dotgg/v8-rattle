// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-object-header.cc, src/heap/cppgc-internal/heap-object-header.h
// What libv8.so has in another form than src/heap/cppgc_internal/heap_object_header.rs, or alone.

use super::*;
use crate::src::heap::cppgc_internal::marking_state::TraceImpl;

impl HeapObjectHeader {
    pub unsafe fn trace_impl(this: *const Self, visitor: *mut Visitor) {
        let gc_info =
            GlobalGCInfoTable::gc_info_from_index(Self::get_gc_info_index::<{ AccessMode::Atomic as u8 }>(this));
        rt::known((*gc_info).trace)(visitor, Self::object_start(this) as *const rt::c_void);
    }

    pub unsafe fn trace_impl_non_atomic(this: *const Self, visitor: *mut Visitor) {
        let gc_info =
            GlobalGCInfoTable::gc_info_from_index(Self::get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(this));
        rt::known((*gc_info).trace)(visitor, Self::object_start(this) as *const rt::c_void);
    }
}

rt::forward!(HeapObjectHeader as TraceImpl<{ AccessMode::Atomic as u8 }>: trace_impl(this: *const Self, visitor: *mut Visitor) = Self::trace_impl);

rt::forward!(HeapObjectHeader as TraceImpl<{ AccessMode::NonAtomic as u8 }>: trace_impl(this: *const Self, visitor: *mut Visitor) = Self::trace_impl_non_atomic);
